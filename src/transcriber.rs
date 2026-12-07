//! Whisper model download/cache and transcription via `whisper-rs` (`whisper.cpp`).

use std::fs::{self, File};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

use crate::config::Config;
use crate::{textproc, vad};

const NO_SPEECH_MAX: f32 = 0.6;
const LOGPROB_MIN: f32 = -1.0;

pub fn model_filename(model_size: &str) -> &'static str {
    match model_size {
        "tiny" => "ggml-tiny.bin",
        "base" => "ggml-base.bin",
        "small" => "ggml-small.bin",
        "medium" => "ggml-medium.bin",
        "large-v3" => "ggml-large-v3.bin",
        "large-v3-turbo" => "ggml-large-v3-turbo.bin",
        _ => "ggml-small.bin",
    }
}

pub fn models_dir() -> PathBuf {
    #[cfg(windows)]
    let dir = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(crate::config::config_dir)
        .join(".cache/openwispr/models");
    #[cfg(target_os = "macos")]
    let dir = std::env::home_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("Library/Caches/OpenWispr/models");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn model_cache_status(model_size: &str) -> (PathBuf, Option<u64>) {
    let path = models_dir().join(model_filename(model_size));
    let size = cached_model_size(&path);
    (path, size)
}

fn cached_model_size(path: &Path) -> Option<u64> {
    model_file_size(&mut File::open(path).ok()?)
}

fn model_file_size(file: &mut File) -> Option<u64> {
    let size = file.metadata().ok()?.len();
    let mut magic = [0; 4];
    file.read_exact(&mut magic).ok()?;
    (size > 1_000_000 && magic == *b"lmgg").then_some(size)
}

pub fn ensure_model_downloaded(model_size: &str) -> Result<PathBuf, String> {
    ensure_model_downloaded_with_progress(model_size, |_, _| {})
}

pub fn ensure_model_downloaded_with_progress(
    model_size: &str,
    mut on_progress: impl FnMut(u64, Option<u64>),
) -> Result<PathBuf, String> {
    let filename = model_filename(model_size);
    let dir = models_dir();
    let dest = dir.join(filename);
    if cached_model_size(&dest).is_some() {
        return Ok(dest);
    }

    let url = format!("https://huggingface.co/ggerganov/whisper.cpp/resolve/main/{filename}");

    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .build();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_body(Some(Duration::from_secs(60 * 60)))
        .build()
        .into();

    let response = agent
        .get(&url)
        .header("Accept-Encoding", "identity")
        .call()
        .map_err(|e| format!("failed to download model {filename}: {e}"))?;

    let total_bytes = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok());

    let mut reader = response.into_body().into_reader();
    let mut out = tempfile::Builder::new()
        .prefix(filename)
        .suffix(".part")
        .tempfile_in(&dir)
        .map_err(|e| format!("failed to create temporary model file in {}: {e}", dir.display()))?;

    let mut downloaded = 0_u64;
    let mut buf = vec![0_u8; 64 * 1024];
    on_progress(0, total_bytes);
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("download read error: {e}"))?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])
            .map_err(|e| format!("download write error: {e}"))?;
        downloaded += n as u64;
        on_progress(downloaded, total_bytes);
    }
    finalize_download(out, &dest, downloaded, total_bytes)?;
    Ok(dest)
}

fn finalize_download(
    mut out: tempfile::NamedTempFile,
    dest: &Path,
    downloaded: u64,
    total_bytes: Option<u64>,
) -> Result<(), String> {
    let file = out.as_file_mut();
    file.flush().map_err(|e| format!("flush failed: {e}"))?;
    file.rewind().map_err(|e| format!("seek failed: {e}"))?;
    if total_bytes.is_some_and(|expected| expected != downloaded)
        || model_file_size(file).is_none()
    {
        return Err(format!("incomplete or invalid model download: {}", dest.display()));
    }

    if cached_model_size(dest).is_none()
        && let Err(e) = out.persist(dest)
        && cached_model_size(dest).is_none()
    {
        return Err(format!("failed to finalize {}: {}", dest.display(), e.error));
    }

    Ok(())
}

pub struct WhisperEngine {
    ctx: WhisperContext,
}

pub struct TranscriptionResult {
    pub text: String,
    pub detected_language: String,
}

impl WhisperEngine {
    pub fn load(model_size: &str, device: &str) -> Result<Self, String> {
        let path = ensure_model_downloaded(model_size)?;
        let use_gpu = device.eq_ignore_ascii_case("cuda") || device.eq_ignore_ascii_case("gpu");

        let mut params = WhisperContextParameters::default();
        params.use_gpu(use_gpu);

        let ctx = match WhisperContext::new_with_params(&path, params) {
            Ok(c) => c,
            Err(_) if use_gpu => {
                // Fall back cleanly to CPU if GPU initialization fails.
                let mut cpu_params = WhisperContextParameters::default();
                cpu_params.use_gpu(false);
                WhisperContext::new_with_params(&path, cpu_params)
                    .map_err(|e| format!("failed to load whisper model on CPU fallback: {e:?}"))?
            }
            Err(e) => return Err(format!("failed to load whisper model: {e:?}")),
        };

        Ok(Self { ctx })
    }

    pub fn transcribe(&self, cfg: &Config, audio: &[f32]) -> Result<TranscriptionResult, String> {
        let processed = if cfg.vad_filter {
            vad::filter_speech(audio)
        } else {
            audio.to_vec()
        };

        // whisper.cpp expects at least ~0.1s of audio (and non-empty buffer).
        if processed.len() < 1600 {
            return Ok(TranscriptionResult {
                text: String::new(),
                detected_language: cfg.language.clone(),
            });
        }

        let strategy = if cfg.beam_size <= 1 {
            SamplingStrategy::Greedy { best_of: 1 }
        } else {
            SamplingStrategy::BeamSearch {
                beam_size: cfg.beam_size as i32,
                patience: -1.0,
            }
        };

        let mut params = FullParams::new(strategy);
        let threads = std::thread::available_parallelism()
            .map(|n| n.get().clamp(1, 8) as i32)
            .unwrap_or(4);
        params.set_n_threads(threads);
        params.set_no_context(true);
        params.set_temperature(0.0);
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);

        let lang = cfg.language.trim();
        let lang_opt = (!lang.is_empty() && lang != "auto" && !lang.contains('\0'))
            .then_some(lang);
        // Whisper's detect_language flag returns before decoding any text.
        params.set_language(lang_opt);

        let prompt_lang = if cfg.auto_punctuation { lang_opt } else { None };
        if let Some(prompt) = textproc::initial_prompt(prompt_lang, &cfg.custom_words) {
            params.set_initial_prompt(&prompt.replace('\0', ""));
        }

        let mut state = self
            .ctx
            .create_state()
            .map_err(|e| format!("create_state failed: {e:?}"))?;
        state
            .full(params, &processed)
            .map_err(|e| format!("whisper full() failed: {e:?}"))?;

        let mut parts = Vec::new();
        for seg in state.as_iter() {
            let no_speech = seg.no_speech_probability();
            let avg_logprob = segment_avg_logprob(&seg);
            if no_speech > NO_SPEECH_MAX && avg_logprob < LOGPROB_MIN {
                continue;
            }
            if let Ok(s) = seg.to_str_lossy() {
                parts.push(s.into_owned());
            }
        }

        let joined = parts.join(" ");
        let cleaned = textproc::clean(&joined, cfg.spoken_punctuation, cfg.auto_punctuation);

        let lang_id = state.full_lang_id_from_state();
        let detected_language = whisper_rs::get_lang_str(lang_id)
            .unwrap_or(if cfg.language.is_empty() { "?" } else { &cfg.language })
            .to_string();

        Ok(TranscriptionResult {
            text: cleaned,
            detected_language,
        })
    }
}

fn segment_avg_logprob(seg: &whisper_rs::WhisperSegment<'_>) -> f32 {
    let n = seg.n_tokens();
    if n <= 0 {
        return 0.0;
    }
    let mut sum = 0.0_f32;
    let mut count = 0_usize;
    for i in 0..n {
        if let Some(tok) = seg.get_token(i) {
            sum += tok.token_data().plog;
            count += 1;
        }
    }
    if count == 0 {
        0.0
    } else {
        sum / count as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_complete_model_downloads_are_published() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("ggml-tiny.bin");
        let size = 1_000_001;
        for (magic, expected, valid) in [
            (b"lmgg", size + 1, false),
            (b"html", size, false),
            (b"lmgg", size, true),
        ] {
            let mut partial = tempfile::NamedTempFile::new_in(dir.path()).unwrap();
            partial.write_all(magic).unwrap();
            partial.as_file().set_len(size).unwrap();
            assert_eq!(finalize_download(partial, &dest, size, Some(expected)).is_ok(), valid);
            assert_eq!(cached_model_size(&dest), valid.then_some(size));
        }
    }
}
