use anyhow::{Context, Result};
use rtrb::Producer;
use std::fs::File;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

/// Decodes any Symphonia-supported file (FLAC, WAV, ALAC, MP3, Ogg, AAC) into interleaved stereo f32 PCM
pub fn decode_file_to_ring(
    path: &Path,
    mut producer: Producer<f32>,
    stop_flag: Arc<AtomicBool>,
) -> Result<()> {
    let file = File::open(path).with_context(|| format!("failed to open {:?}", path))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let probed = symphonia::default::get_probe().format(
        &hint,
        mss,
        &FormatOptions::default(),
        &MetadataOptions::default(),
    )?;

    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .context("no supported audio tracks found")?;

    let track_id = track.id;
    let mut decoder =
        symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default())?;

    let mut sample_buf: Option<SampleBuffer<f32>> = None;

    while !stop_flag.load(Ordering::Relaxed) {
        let packet = match format.next_packet() {
            Ok(pkt) => pkt,
            Err(SymphoniaError::IoError(err))
                if err.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(SymphoniaError::ResetRequired) => continue,
            Err(err) => return Err(err.into()),
        };

        if packet.track_id() != track_id {
            continue;
        }

        let decoded = decoder.decode(&packet)?;
        let spec = *decoded.spec();
        let channels = spec.channels.count();

        let buf = sample_buf.get_or_insert_with(|| {
            SampleBuffer::<f32>::new(decoded.capacity() as u64, spec)
        });
        buf.copy_interleaved_ref(decoded);

        let samples = buf.samples();
        let mut idx = 0;
        while idx < samples.len() && !stop_flag.load(Ordering::Relaxed) {
            if producer.slots() >= 2 {
                let (l, r) = if channels == 1 {
                    (samples[idx], samples[idx])
                } else {
                    (samples[idx], samples[idx + 1])
                };
                let _ = producer.push(l);
                let _ = producer.push(r);
                idx += channels.max(1);
            } else {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        }
    }

    Ok(())
}
