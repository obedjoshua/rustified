use crate::decoder::decode_file_to_ring;
use crate::dsp_chain::MasterDspProcessor;
use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rtrb::RingBuffer;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

pub struct AudioEngine {
    _stream: cpal::Stream,
    _active_stream: Option<cpal::Stream>,
    sample_rate: u32,
    stop_flag: Arc<AtomicBool>,
    pending_eq: Arc<Mutex<Option<[f32; 10]>>>,
    paused: Arc<AtomicBool>,
    volume_bits: Arc<AtomicU32>,
}

impl AudioEngine {
    pub fn new() -> Result<Self> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .context("no default audio output device found")?;

        let supported_config = device.default_output_config()?;
        let sample_rate = supported_config.sample_rate().0;
        let channels = supported_config.channels() as usize;

        let (producer, mut consumer) = RingBuffer::<f32>::new(sample_rate as usize * 4);
        let producer_slot = Arc::new(Mutex::new(Some(producer)));
        let pending_eq: Arc<Mutex<Option<[f32; 10]>>> = Arc::new(Mutex::new(None));
        let pending_eq_rt = Arc::clone(&pending_eq);
        let paused = Arc::new(AtomicBool::new(false));
        let paused_rt = Arc::clone(&paused);
        let volume_bits = Arc::new(AtomicU32::new(1.0f32.to_bits()));
        let volume_rt = Arc::clone(&volume_bits);

        let mut dsp = MasterDspProcessor::new(sample_rate as f32);

        let err_fn = |err| tracing::error!("cpal audio stream error: {err}");
        let config: cpal::StreamConfig = supported_config.into();

        let stream = device.build_output_stream(
            &config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                if paused_rt.load(Ordering::Relaxed) {
                    data.fill(0.0);
                    return;
                }
                if let Ok(mut guard) = pending_eq_rt.try_lock() {
                    if let Some(gains) = guard.take() {
                        dsp.set_gains(&gains);
                    }
                }
                let vol = f32::from_bits(volume_rt.load(Ordering::Relaxed));

                for frame in data.chunks_mut(channels.max(1)) {
                    let (raw_l, raw_r) = if consumer.slots() >= 2 {
                        (
                            consumer.pop().unwrap_or(0.0),
                            consumer.pop().unwrap_or(0.0),
                        )
                    } else {
                        (0.0, 0.0)
                    };

                    let (out_l, out_r) = dsp.process_stereo_frame(raw_l, raw_r);
                    if !frame.is_empty() {
                        frame[0] = out_l * vol;
                    }
                    if frame.len() > 1 {
                        frame[1] = out_r * vol;
                    }
                    for extra in frame.iter_mut().skip(2) {
                        *extra = 0.0;
                    }
                }
            },
            err_fn,
            None,
        )?;

        stream.play()?;
        std::mem::forget(producer_slot);

        Ok(Self {
            _stream: stream,
            _active_stream: None,
            sample_rate,
            stop_flag: Arc::new(AtomicBool::new(false)),
            pending_eq,
            paused,
            volume_bits,
        })
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Relaxed);
    }

    pub fn set_volume(&self, vol: f32) {
        self.volume_bits
            .store(vol.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn set_eq_gains(&self, gains_db: [f32; 10]) {
        if let Ok(mut guard) = self.pending_eq.lock() {
            *guard = Some(gains_db);
        }
    }

    pub fn play_local_file(&mut self, path: PathBuf) -> Result<()> {
        self.stop_flag.store(true, Ordering::SeqCst);
        let stop_flag = Arc::new(AtomicBool::new(false));
        self.stop_flag = Arc::clone(&stop_flag);

        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .context("no default audio output device found")?;
        let supported_config = device.default_output_config()?;
        let sample_rate = supported_config.sample_rate().0;
        let channels = supported_config.channels() as usize;

        let (producer, mut consumer) = RingBuffer::<f32>::new(sample_rate as usize * 4);
        let pending_eq_rt = Arc::clone(&self.pending_eq);
        let paused_rt = Arc::clone(&self.paused);
        let volume_rt = Arc::clone(&self.volume_bits);
        let mut dsp = MasterDspProcessor::new(sample_rate as f32);

        std::thread::Builder::new()
            .name("pulsedeck-decoder".into())
            .spawn(move || {
                if let Err(err) = decode_file_to_ring(&path, producer, stop_flag) {
                    tracing::error!("decoder error: {err:#}");
                }
            })?;

        let stream = device.build_output_stream(
            &supported_config.into(),
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                if paused_rt.load(Ordering::Relaxed) {
                    data.fill(0.0);
                    return;
                }
                if let Ok(mut guard) = pending_eq_rt.try_lock() {
                    if let Some(gains) = guard.take() {
                        dsp.set_gains(&gains);
                    }
                }
                let vol = f32::from_bits(volume_rt.load(Ordering::Relaxed));

                for frame in data.chunks_mut(channels.max(1)) {
                    let (raw_l, raw_r) = if consumer.slots() >= 2 {
                        (
                            consumer.pop().unwrap_or(0.0),
                            consumer.pop().unwrap_or(0.0),
                        )
                    } else {
                        (0.0, 0.0)
                    };
                    let (out_l, out_r) = dsp.process_stereo_frame(raw_l, raw_r);
                    if !frame.is_empty() {
                        frame[0] = out_l * vol;
                    }
                    if frame.len() > 1 {
                        frame[1] = out_r * vol;
                    }
                }
            },
            |err| tracing::error!("cpal error: {err}"),
            None,
        )?;

        self.paused.store(false, Ordering::Relaxed);
        stream.play()?;
        self._active_stream = Some(stream);
        Ok(())
    }
}
