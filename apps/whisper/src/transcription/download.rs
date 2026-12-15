use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::transcription::catalog::{self, ModelInfo};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DownloadProgress {
    pub received: u64,
    pub total: Option<u64>,
}

impl DownloadProgress {
    pub fn fraction(&self) -> Option<f32> {
        self.total
            .filter(|total| *total > 0)
            .map(|total| (self.received as f64 / total as f64) as f32)
    }
}

#[derive(Clone, Debug, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

#[derive(Debug)]
pub enum DownloadError {
    Cancelled,
    Http(String),
    Io(std::io::Error),
}

impl fmt::Display for DownloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DownloadError::Cancelled => write!(f, "download cancelled"),
            DownloadError::Http(detail) => write!(f, "{detail}"),
            DownloadError::Io(error) => write!(f, "{error}"),
        }
    }
}

impl From<std::io::Error> for DownloadError {
    fn from(error: std::io::Error) -> Self {
        DownloadError::Io(error)
    }
}

impl From<ureq::Error> for DownloadError {
    fn from(error: ureq::Error) -> Self {
        match error {
            ureq::Error::Io(error) => DownloadError::Io(error),
            other => DownloadError::Http(other.to_string()),
        }
    }
}

impl From<zip::result::ZipError> for DownloadError {
    fn from(error: zip::result::ZipError) -> Self {
        DownloadError::Io(std::io::Error::other(error))
    }
}

struct Part {
    url: String,
    destination: PathBuf,
    total: Option<u64>,
}

const CHUNK_BYTES: usize = 1 << 20;

pub fn download(
    model: &ModelInfo,
    cancel: &CancelToken,
    on_progress: &mut dyn FnMut(DownloadProgress),
) -> Result<PathBuf, DownloadError> {
    let result = download_parts(model, cancel, on_progress);
    if matches!(result, Err(DownloadError::Cancelled)) {
        catalog::delete(model)?;
    }
    result
}

fn download_parts(
    model: &ModelInfo,
    cancel: &CancelToken,
    on_progress: &mut dyn FnMut(DownloadProgress),
) -> Result<PathBuf, DownloadError> {
    std::fs::create_dir_all(catalog::models_dir())?;
    let agent = agent();
    let bin = catalog::model_path(model);
    let encoder = catalog::coreml_encoder_dir(model);
    let mut parts = Vec::new();
    if !bin.is_file() || catalog::incomplete_path(&bin).exists() {
        parts.push(part(&agent, model.file_name, bin.clone())?);
    }
    if let (Some(encoder), Some(zip), Some(zip_name)) = (
        &encoder,
        catalog::coreml_encoder_zip_path(model),
        model.coreml_encoder_zip,
    ) && !encoder.is_dir()
        && !zip.is_file()
    {
        parts.push(part(&agent, zip_name, zip)?);
    }
    let total = parts.iter().map(|part| part.total).sum::<Option<u64>>();
    let mut done = 0;
    for part in &parts {
        fetch(&agent, part, cancel, &mut |received| {
            on_progress(DownloadProgress {
                received: done + received,
                total,
            })
        })?;
        done += part.total.unwrap_or(0);
    }
    if let (Some(encoder), Some(zip)) = (&encoder, catalog::coreml_encoder_zip_path(model))
        && zip.is_file()
    {
        unpack(&zip, encoder)?;
    }
    Ok(bin)
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_per_read(Some(Duration::from_secs(30)))
        .build()
        .into()
}

fn part(agent: &ureq::Agent, file_name: &str, destination: PathBuf) -> Result<Part, DownloadError> {
    let url = format!("{}/{file_name}", catalog::REPOSITORY_URL);
    let response = agent.head(&url).call()?;
    let total = response
        .headers()
        .get("content-length")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok());
    Ok(Part {
        url,
        destination,
        total,
    })
}

fn fetch(
    agent: &ureq::Agent,
    part: &Part,
    cancel: &CancelToken,
    on_received: &mut dyn FnMut(u64),
) -> Result<(), DownloadError> {
    let partial = catalog::incomplete_path(&part.destination);
    let mut offset = std::fs::metadata(&partial)
        .map(|meta| meta.len())
        .unwrap_or(0);
    if part.total.is_some_and(|total| offset > total) {
        offset = 0;
    }
    if part.total != Some(offset) || offset == 0 {
        let mut request = agent.get(&part.url);
        if offset > 0 {
            request = request.header("Range", format!("bytes={offset}-"));
        }
        let response = request.call()?;
        let resumed = response.status().as_u16() == 206;
        if !resumed {
            offset = 0;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .append(resumed)
            .truncate(!resumed)
            .open(&partial)?;
        let mut reader = response.into_body().into_reader();
        let mut buffer = vec![0u8; CHUNK_BYTES];
        on_received(offset);
        loop {
            if cancel.is_cancelled() {
                return Err(DownloadError::Cancelled);
            }
            let read = reader.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            file.write_all(&buffer[..read])?;
            offset += read as u64;
            on_received(offset);
        }
        file.sync_all()?;
    }
    if let Some(total) = part.total
        && offset != total
    {
        return Err(DownloadError::Http(format!(
            "{}: received {offset} of {total} bytes",
            part.url
        )));
    }
    std::fs::rename(&partial, &part.destination)?;
    Ok(())
}

fn unpack(zip: &Path, encoder: &Path) -> Result<(), DownloadError> {
    let staging = catalog::unpack_dir(encoder);
    if staging.exists() {
        std::fs::remove_dir_all(&staging)?;
    }
    zip::ZipArchive::new(File::open(zip)?)?.extract(&staging)?;
    let nested = staging.join(encoder.file_name().unwrap_or_default());
    if nested.is_dir() {
        std::fs::rename(&nested, encoder)?;
        std::fs::remove_dir_all(&staging)?;
    } else {
        std::fs::rename(&staging, encoder)?;
    }
    std::fs::remove_file(zip)?;
    Ok(())
}
