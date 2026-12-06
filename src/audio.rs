//! Microphone enumeration, audio capture (`cpal`), and 16 kHz resampling.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, mpsc};

use crate::win_input;

pub const SAMPLE_RATE: u32 = 16_000;

const DEVICE_ALIASES: &[&str] = &[
    "Microsoft Sound Mapper",
    "Первичный драйвер",
    "Primary Sound Capture",
];

pub fn clean_device_name(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn device_display_name(device: &cpal::Device) -> String {
    device
        .description()
        .map(|d| clean_device_name(d.name()))
        .unwrap_or_else(|_| clean_device_name(&device.to_string()))
}

pub fn default_input_device_name() -> Option<String> {
    cpal::default_host()
        .default_input_device()
        .map(|d| device_display_name(&d))
}

pub fn list_input_devices() -> Vec<String> {
    let mut names = Vec::new();
    let host = cpal::default_host();
    let Ok(devices) = host.input_devices() else {
        return names;
    };
    for dev in devices {
        let name = device_display_name(&dev);
        if !name.is_empty()
            && !names.contains(&name)
            && !DEVICE_ALIASES.iter().any(|a| name.starts_with(a))
        {
            names.push(name);
        }
    }
    names
}

pub fn resolve_input_device(name: &str) -> Option<cpal::Device> {
    let host = cpal::default_host();
    if !name.is_empty()
        && let Ok(devices) = host.input_devices()
    {
        for dev in devices {
            if device_display_name(&dev) == name {
                return Some(dev);
            }
        }
    }
    host.default_input_device()
}

pub fn downmix_to_mono(samples: &[f32], channels: usize) -> Vec<f32> {
    if channels <= 1 || samples.is_empty() {
        return samples.to_vec();
    }
    samples
        .chunks_exact(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect()
}

pub fn resample_linear(audio: &[f32], src_rate: u32, dst_rate: u32) -> Vec<f32> {
    if src_rate == dst_rate || audio.is_empty() || src_rate == 0 {
        return audio.to_vec();
    }
    let out_len = ((audio.len() as f64) * (dst_rate as f64) / (src_rate as f64)).round() as usize;
    if out_len == 0 {
        return Vec::new();
    }
    if audio.len() == 1 {
        return vec![audio[0]; out_len];
    }

    let mut out = Vec::with_capacity(out_len);
    let last_idx = (audio.len() - 1) as f64;
    for i in 0..out_len {
        let pos = (i as f64) * (src_rate as f64) / (dst_rate as f64);
        let idx = (pos.floor() as usize).min(audio.len() - 1);
        let frac = (pos - idx as f64) as f32;
        let s0 = audio[idx];
        let s1 = audio[(idx + 1).min(audio.len() - 1)];
        let _ = last_idx;
        out.push(s0 + (s1 - s0) * frac);
    }
    out
}

enum Cmd {
    Start {
        device_name: String,
        ack: mpsc::Sender<bool>,
    },
    Stop {
        reply: mpsc::Sender<Option<Vec<f32>>>,
    },
}

struct ActiveCapture {
    _stream: cpal::Stream,
    samples: Arc<Mutex<Vec<f32>>>,
    sample_rate: u32,
    channels: usize,
}

/// Captures microphone audio into memory on a dedicated audio thread.
pub struct Recorder {
    tx: mpsc::Sender<Cmd>,
    recording: Arc<AtomicBool>,
}

impl Recorder {
    pub fn new() -> std::io::Result<Self> {
        let (tx, rx) = mpsc::channel::<Cmd>();
        let recording = Arc::new(AtomicBool::new(false));
        let rec_flag = Arc::clone(&recording);

        std::thread::Builder::new()
            .name("openwispr-audio".to_string())
            .spawn(move || Self::worker_loop(rx, rec_flag))?;

        Ok(Self { tx, recording })
    }

    pub fn is_recording(&self) -> bool {
        self.recording.load(Ordering::SeqCst)
    }

    pub fn start(&self, device_name: &str) -> bool {
        let (ack_tx, ack_rx) = mpsc::channel();
        if self
            .tx
            .send(Cmd::Start {
                device_name: device_name.to_string(),
                ack: ack_tx,
            })
            .is_err()
        {
            return false;
        }
        let ok = ack_rx.recv().unwrap_or(false);
        if ok {
            win_input::beep(880, 120);
        }
        ok
    }

    pub fn stop(&self) -> Option<Vec<f32>> {
        let (reply_tx, reply_rx) = mpsc::channel();
        if self.tx.send(Cmd::Stop { reply: reply_tx }).is_err() {
            return None;
        }
        let audio = reply_rx.recv().ok().flatten();
        win_input::beep(440, 120);
        audio
    }

    fn worker_loop(rx: mpsc::Receiver<Cmd>, rec_flag: Arc<AtomicBool>) {
        let mut active: Option<ActiveCapture> = None;

        while let Ok(cmd) = rx.recv() {
            match cmd {
                Cmd::Start { device_name, ack } => {
                    if active.is_some() {
                        let _ = ack.send(false);
                        continue;
                    }
                    match open_capture(&device_name) {
                        Ok(cap) => {
                            active = Some(cap);
                            rec_flag.store(true, Ordering::SeqCst);
                            let _ = ack.send(true);
                        }
                        Err(e) => {
                            eprintln!("openwispr: could not open microphone: {e}");
                            rec_flag.store(false, Ordering::SeqCst);
                            let _ = ack.send(false);
                        }
                    }
                }
                Cmd::Stop { reply } => {
                    rec_flag.store(false, Ordering::SeqCst);
                    let Some(cap) = active.take() else {
                        let _ = reply.send(None);
                        continue;
                    };
                    drop(cap._stream);
                    let raw = cap.samples.lock().map(|mut g| std::mem::take(&mut *g)).unwrap_or_default();
                    if raw.is_empty() {
                        let _ = reply.send(None);
                        continue;
                    }
                    let mono = downmix_to_mono(&raw, cap.channels);
                    let resampled = resample_linear(&mono, cap.sample_rate, SAMPLE_RATE);
                    let _ = reply.send(Some(resampled));
                }
            }
        }
    }
}

/// Monitors live microphone input peak level (`0.0..=1.0`) for UI testing.
pub struct MicMonitor {
    level_bits: Arc<AtomicU32>,
    stop_tx: Option<mpsc::Sender<()>>,
}

impl MicMonitor {
    pub fn start(device_name: &str) -> Result<Self, String> {
        let level_bits = Arc::new(AtomicU32::new(0.0_f32.to_bits()));
        let level_cb = Arc::clone(&level_bits);
        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();
        let dev = device_name.to_string();

        std::thread::Builder::new()
            .name("openwispr-mic-test".to_string())
            .spawn(move || {
                let on_audio: SampleSink = Arc::new(move |chunk: &[f32]| {
                    let peak = chunk.iter().fold(0.0_f32, |m, &s| m.max(s.abs()));
                    let prev = f32::from_bits(level_cb.load(Ordering::Relaxed));
                    let smoothed = if peak > prev {
                        peak
                    } else {
                        prev * 0.85 + peak * 0.15
                    };
                    level_cb.store(smoothed.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
                });

                match open_stream_with_sink(&dev, on_audio) {
                    Ok((stream, _, _)) => {
                        let _ = ready_tx.send(Ok(()));
                        let _ = stop_rx.recv();
                        drop(stream);
                    }
                    Err(e) => {
                        let _ = ready_tx.send(Err(e));
                    }
                }
            })
            .map_err(|e| e.to_string())?;

        ready_rx
            .recv()
            .map_err(|_| "mic monitor thread exited".to_string())??;

        Ok(Self {
            level_bits,
            stop_tx: Some(stop_tx),
        })
    }

    pub fn level(&self) -> f32 {
        f32::from_bits(self.level_bits.load(Ordering::Relaxed))
    }
}

impl Drop for MicMonitor {
    fn drop(&mut self) {
        if let Some(tx) = self.stop_tx.take() {
            let _ = tx.send(());
        }
    }
}

type SampleSink = Arc<dyn Fn(&[f32]) + Send + Sync>;

fn open_capture(device_name: &str) -> Result<ActiveCapture, String> {
    let samples = Arc::new(Mutex::new(Vec::<f32>::new()));
    let samples_cb = Arc::clone(&samples);
    let sink: SampleSink = Arc::new(move |chunk: &[f32]| {
        if let Ok(mut buf) = samples_cb.lock() {
            buf.extend_from_slice(chunk);
        }
    });
    let (stream, sample_rate, channels) = open_stream_with_sink(device_name, sink)?;
    Ok(ActiveCapture {
        _stream: stream,
        samples,
        sample_rate,
        channels,
    })
}

fn open_stream_with_sink(
    device_name: &str,
    on_samples: SampleSink,
) -> Result<(cpal::Stream, u32, usize), String> {
    let device = resolve_input_device(device_name)
        .ok_or_else(|| "no audio input device available".to_string())?;

    let default_cfg = device
        .default_input_config()
        .map_err(|e| format!("default_input_config failed: {e}"))?;

    let supported_configs: Vec<_> = device
        .supported_input_configs()
        .map(|it| it.collect())
        .unwrap_or_default();

    // Prefer 16 kHz mono if supported, else use the device's default config.
    let (chosen_rate, chosen_channels, chosen_format) = if supported_configs.iter().any(|r| {
        r.channels() == 1
            && r.min_sample_rate() <= SAMPLE_RATE
            && r.max_sample_rate() >= SAMPLE_RATE
            && r.sample_format() == SampleFormat::F32
    }) {
        (SAMPLE_RATE, 1, SampleFormat::F32)
    } else {
        (
            default_cfg.sample_rate(),
            default_cfg.channels(),
            default_cfg.sample_format(),
        )
    };

    let config = StreamConfig {
        channels: chosen_channels,
        sample_rate: chosen_rate,
        buffer_size: cpal::BufferSize::Default,
    };

    let stream = match chosen_format {
        SampleFormat::F32 => device.build_input_stream(
            config,
            move |data: &[f32], _| on_samples(data),
            |err| eprintln!("openwispr: audio stream error: {err}"),
            None,
        ),
        SampleFormat::U8 => converted_input_stream::<u8>(&device, config, on_samples),
        SampleFormat::I16 => converted_input_stream::<i16>(&device, config, on_samples),
        SampleFormat::U16 => converted_input_stream::<u16>(&device, config, on_samples),
        SampleFormat::I24 => converted_input_stream::<cpal::I24>(&device, config, on_samples),
        SampleFormat::I32 => converted_input_stream::<i32>(&device, config, on_samples),
        SampleFormat::I64 => converted_input_stream::<i64>(&device, config, on_samples),
        SampleFormat::F64 => converted_input_stream::<f64>(&device, config, on_samples),
        other => {
            return Err(format!("unsupported sample format: {other:?}"));
        }
    }
    .map_err(|e| format!("build_input_stream failed: {e}"))?;

    stream
        .play()
        .map_err(|e| format!("stream.play failed: {e}"))?;

    Ok((stream, chosen_rate, chosen_channels as usize))
}

fn converted_input_stream<T: SizedSample>(
    device: &cpal::Device,
    config: StreamConfig,
    on_samples: SampleSink,
) -> Result<cpal::Stream, cpal::Error>
where
    f32: FromSample<T>,
{
    device.build_input_stream(
        config,
        move |data: &[T], _| {
            let samples: Vec<f32> = data.iter().copied().map(f32::from_sample_).collect();
            on_samples(&samples);
        },
        |err| eprintln!("openwispr: audio stream error: {err}"),
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resamples_length_and_values() {
        let input: Vec<f32> = (0..480).map(|i| (i as f32) / 480.0).collect();
        let out = resample_linear(&input, 48_000, 16_000);
        assert_eq!(out.len(), 160);
        assert!((out[0] - 0.0).abs() < 1e-4);
    }

    #[test]
    fn downmixes_stereo() {
        let stereo = vec![0.2, 0.6, -0.4, 0.4];
        assert_eq!(downmix_to_mono(&stereo, 2), vec![0.4, 0.0]);
    }
}
