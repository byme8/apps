use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelInfo {
    pub id: &'static str,
    pub display_name: &'static str,
    pub role: &'static str,
    pub file_name: &'static str,
    pub approx_bytes: u64,
    pub coreml_encoder_zip: Option<&'static str>,
}

pub const DEFAULT_MODEL_ID: &str = "large-v3-turbo";

pub const MODELS: &[ModelInfo] = &[
    ModelInfo {
        id: "large-v3-turbo",
        display_name: "Large v3 Turbo",
        role: "Recommended: near large-v3 accuracy at a fraction of the latency",
        file_name: "ggml-large-v3-turbo.bin",
        approx_bytes: 1_624_555_275,
        coreml_encoder_zip: Some("ggml-large-v3-turbo-encoder.mlmodelc.zip"),
    },
    ModelInfo {
        id: "large-v3",
        display_name: "Large v3",
        role: "Most accurate, slowest",
        file_name: "ggml-large-v3.bin",
        approx_bytes: 3_095_033_483,
        coreml_encoder_zip: Some("ggml-large-v3-encoder.mlmodelc.zip"),
    },
    ModelInfo {
        id: "small",
        display_name: "Small",
        role: "Fast and light, less accurate",
        file_name: "ggml-small.bin",
        approx_bytes: 487_601_967,
        coreml_encoder_zip: Some("ggml-small-encoder.mlmodelc.zip"),
    },
];

pub const REPOSITORY_URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

pub const INCOMPLETE_SUFFIX: &str = ".incomplete";

pub fn find(id: &str) -> Option<&'static ModelInfo> {
    MODELS.iter().find(|model| model.id == id)
}

pub fn models_dir() -> PathBuf {
    crate::settings::data_dir().join("models")
}

pub fn model_path(model: &ModelInfo) -> PathBuf {
    models_dir().join(model.file_name)
}

pub fn coreml_encoder_dir(model: &ModelInfo) -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    model.coreml_encoder_zip?;
    let stem = Path::new(model.file_name).file_stem()?.to_str()?;
    Some(models_dir().join(format!("{stem}-encoder.mlmodelc")))
}

pub fn coreml_encoder_zip_path(model: &ModelInfo) -> Option<PathBuf> {
    coreml_encoder_dir(model)?;
    model.coreml_encoder_zip.map(|zip| models_dir().join(zip))
}

pub fn incomplete_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(INCOMPLETE_SUFFIX);
    PathBuf::from(name)
}

pub fn is_installed(model: &ModelInfo) -> bool {
    let bin = model_path(model);
    if !bin.is_file() || incomplete_path(&bin).exists() {
        return false;
    }
    match coreml_encoder_dir(model) {
        Some(encoder) => {
            encoder.is_dir() && coreml_encoder_zip_path(model).is_none_or(|zip| !zip.exists())
        }
        None => true,
    }
}

pub fn installed() -> Vec<&'static ModelInfo> {
    MODELS.iter().filter(|model| is_installed(model)).collect()
}

pub fn delete(model: &ModelInfo) -> std::io::Result<()> {
    let bin = model_path(model);
    let mut files = vec![incomplete_path(&bin), bin];
    if let Some(zip) = coreml_encoder_zip_path(model) {
        files.push(incomplete_path(&zip));
        files.push(zip);
    }
    for file in files {
        ignore_missing(std::fs::remove_file(&file))?;
    }
    if let Some(encoder) = coreml_encoder_dir(model) {
        ignore_missing(std::fs::remove_dir_all(unpack_dir(&encoder)))?;
        ignore_missing(std::fs::remove_dir_all(&encoder))?;
    }
    Ok(())
}

pub fn unpack_dir(encoder_dir: &Path) -> PathBuf {
    let mut name = encoder_dir.as_os_str().to_owned();
    name.push(".unpacking");
    PathBuf::from(name)
}

fn ignore_missing(result: std::io::Result<()>) -> std::io::Result<()> {
    match result {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}
