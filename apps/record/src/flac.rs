use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

use flacenc::bitsink::ByteSink;
use flacenc::component::{BitRepr, Stream};
use flacenc::config::Encoder;
use flacenc::error::{Verified, Verify};
use flacenc::source::{Context, Fill, FrameBuf};

const BITS: usize = 24;

pub struct FlacSink {
    out: BufWriter<File>,
    config: Verified<Encoder>,
    stream: Stream,
    buffer: (FrameBuf, Context),
    pending: Vec<i32>,
    block: usize,
    channels: usize,
}

fn bytes<T: BitRepr>(item: &T) -> Result<Vec<u8>, String> {
    let mut sink = ByteSink::new();
    item.write(&mut sink)
        .map_err(|e| format!("FLAC output failed: {e:?}"))?;
    Ok(sink.as_slice().to_vec())
}

impl FlacSink {
    pub fn write(&mut self, samples: &[f32]) -> Result<(), String> {
        let scale = ((1 << (BITS - 1)) - 1) as f32;
        self.pending.extend(
            samples
                .iter()
                .map(|&s| (s.clamp(-1.0, 1.0) * scale).round() as i32),
        );
        let whole = self.block * self.channels;
        let mut at = 0;
        while self.pending.len() - at >= whole {
            let chunk = self.pending[at..at + whole].to_vec();
            self.encode(&chunk)?;
            at += whole;
        }
        self.pending.drain(..at);
        Ok(())
    }

    fn encode(&mut self, interleaved: &[i32]) -> Result<(), String> {
        self.buffer
            .fill_interleaved(interleaved)
            .map_err(|e| format!("{e:?}"))?;
        let number = self.buffer.1.current_frame_number().unwrap_or(0);
        let frame = flacenc::encode_fixed_size_frame(
            &self.config,
            &self.buffer.0,
            number,
            self.stream.stream_info(),
        )
        .map_err(|e| format!("FLAC encoding failed: {e:?}"))?;
        self.stream.stream_info_mut().update_frame_info(&frame);
        self.out
            .write_all(&bytes(&frame)?)
            .map_err(|e| e.to_string())
    }

    fn finish(mut self) -> Result<(), String> {
        if !self.pending.is_empty() {
            let rest = std::mem::take(&mut self.pending);
            self.encode(&rest)?;
        }
        let digest = self.buffer.1.md5_digest();
        let info = self.stream.stream_info_mut();
        info.set_md5_digest(&digest);
        info.set_block_sizes(self.block, self.block)
            .map_err(|e| format!("{e:?}"))?;
        let header = bytes(&self.stream)?;
        self.out
            .seek(SeekFrom::Start(0))
            .map_err(|e| e.to_string())?;
        self.out.write_all(&header).map_err(|e| e.to_string())?;
        self.out.flush().map_err(|e| e.to_string())
    }
}

pub fn write_stream<R>(
    path: &Path,
    rate: u32,
    channels: u16,
    body: impl FnOnce(&mut FlacSink) -> Result<R, String>,
) -> Result<R, String> {
    let config = Encoder::default()
        .into_verified()
        .map_err(|e| format!("FLAC setup failed: {e:?}"))?;
    let block = config.block_size;
    let ch = channels as usize;
    let mut stream =
        Stream::new(rate as usize, ch, BITS).map_err(|e| format!("FLAC setup failed: {e:?}"))?;
    stream
        .stream_info_mut()
        .set_block_sizes(block, block)
        .map_err(|e| format!("FLAC setup failed: {e:?}"))?;
    let buffer = (
        FrameBuf::with_size(ch, block).map_err(|e| format!("FLAC setup failed: {e:?}"))?,
        Context::new(BITS, ch),
    );
    let file = File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut out = BufWriter::new(file);
    out.write_all(&bytes(&stream)?).map_err(|e| e.to_string())?;
    let mut sink = FlacSink {
        out,
        config,
        stream,
        buffer,
        pending: Vec::new(),
        block,
        channels: ch,
    };
    let result = body(&mut sink);
    sink.finish()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    result
}
