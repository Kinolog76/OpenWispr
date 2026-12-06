//! Microphone enumeration, audio capture (`cpal`), and 16 kHz resampling.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};
use std::sync::atomic::{AtomicBool, Ordering};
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
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<Cmd>();
        let recording = Arc::new(AtomicBool::new(false));
        let rec_flag = Arc::clone(&recording);

        std::thread::Builder::new()
            .name("openwispr-audio".to_string())
            .spawn(move || Self::worker_loop(rx, rec_flag))
            .expect("spawn audio recorder thread");

        Self { tx, recording }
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
                    let raw = cap.samples.lock().map(|g| g.clone()).unwrap_or_default();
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

impl Default for Recorder {
    fn default() -> Self {
        Self::new()
    }
}

fn open_capture(device_name: &str) -> Result<ActiveCapture, String> {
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
    let (chosen_rate, chosen_channels, chosen_format) = if let Some(range) = supported_configs
        .iter()
        .find(|r| {
            r.channels() >= 1
                && r.min_sample_rate() <= SAMPLE_RATE
                && r.max_sample_rate() >= SAMPLE_RATE
                && r.sample_format() == SampleFormat::F32
        }) {
        (SAMPLE_RATE, 1_u16.max(range.channels().min(1)), SampleFormat::F32)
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

    let samples = Arc::new(Mutex::new(Vec::<f32>::new()));
    let samples_cb = Arc::clone(&samples);

    let err_fn = |err| {
        eprintln!("openwispr: audio stream error: {err}");
    };

    let stream = match chosen_format {
        SampleFormat::F32 => device.build_input_stream(
            config,
            move |data: &[f32], _| {
                if let Ok(mut buf) = samples_cb.lock() {
                    buf.extend_from_slice(data);
                }
            },
            err_fn,
            None,
        ),
        SampleFormat::I16 => device.build_input_stream(
            config,
            move |data: &[i16], _| {
                if let Ok(mut buf) = samples_cb.lock() {
                    buf.extend(data.iter().map(|&s| s as f32 / i16::MAX as f32));
                }
            },
            err_fn,
            None,
        ),
        SampleFormat::U16 => device.build_input_stream(
            config,
            move |data: &[u16], _| {
                if let Ok(mut buf) = samples_cb.lock() {
                    buf.extend(
                        data.iter()
                            .map(|&s| (s as f32 - 32768.0) / 32768.0),
                    );
                }
            },
            err_fn,
            None,
        ),
        other => {
            return Err(format!("unsupported sample format: {other:?}"));
        }
    }
    .map_err(|e| format!("build_input_stream failed: {e}"))?;

    stream
        .play()
        .map_err(|e| format!("stream.play failed: {e}"))?;

    Ok(ActiveCapture {
        _stream: stream,
        samples,
        sample_rate: chosen_rate,
        channels: chosen_channels as usize,
    })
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
