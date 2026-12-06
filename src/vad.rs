//! Silero VAD speech filtering using zero-dependency C bindings (`silero-vad-crs`).

use silero_vad_crs::{
    SileroVad, TimestampConfig, get_timestamps_from_probs_with_config,
};

const SAMPLE_RATE: usize = 16_000;
const MIN_SILENCE_MS: usize = 300;
const SPEECH_PAD_MS: usize = 400;

/// Keep only speech segments from 16 kHz mono f32 audio.
///
/// Mirrors OpenWispr's `VAD_PARAMETERS` (`min_silence_duration_ms = 300`,
/// `speech_pad_ms = 400`). Returns an empty vector if no speech is detected,
/// or falls back to the original audio on unexpected VAD initialization error.
pub fn filter_speech(audio: &[f32]) -> Vec<f32> {
    if audio.is_empty() {
        return Vec::new();
    }

    let Ok(mut vad) = SileroVad::new() else {
        return audio.to_vec();
    };

    let Ok(probs) = vad.forward_audio(audio) else {
        return audio.to_vec();
    };

    let cfg = TimestampConfig {
        sampling_rate: SAMPLE_RATE,
        min_silence_duration_ms: MIN_SILENCE_MS,
        speech_pad_ms: SPEECH_PAD_MS,
        ..TimestampConfig::default()
    };

    let segments = get_timestamps_from_probs_with_config(&probs, audio.len(), cfg);
    if segments.is_empty() {
        return Vec::new();
    }

    let total_len: usize = segments
        .iter()
        .map(|s| s.end.min(audio.len()).saturating_sub(s.start))
        .sum();
    let mut out = Vec::with_capacity(total_len);
    for seg in segments {
        let start = seg.start.min(audio.len());
        let end = seg.end.min(audio.len());
        if start < end {
            out.extend_from_slice(&audio[start..end]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_is_filtered_out() {
        let silence = vec![0.0_f32; 16_000 * 2];
        let filtered = filter_speech(&silence);
        assert!(filtered.is_empty());
    }
}
