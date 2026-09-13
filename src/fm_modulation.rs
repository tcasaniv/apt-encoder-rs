/// Módulo de modulación FM y generación de señal I/Q para APT
///
/// Compatible con SDRs como HackRF, PlutoSDR, RTL-SDR, USRP, BladeRF y LimeSDR.
///
/// Parámetros estándar de transmisión FM para NOAA APT:
/// - Frecuencia de audio base: 11025 Hz / 12000 Hz (subportadora AM a 2400 Hz)
/// - Desviación máxima FM: 17 kHz (típica NOAA APT: 17 kHz a 25 kHz)
/// - Tasa de muestreo I/Q configurable: 288 kHz, 1 MHz, 2.4 MHz, etc. (default: 288 kHz / 1 MHz)
use std::f32::consts::PI;

pub const DEFAULT_SDR_SAMPLE_RATE: u32 = 288_000;
pub const DEFAULT_FM_MAX_DEVIATION: f32 = 17_000.0;

/// Modula una señal de audio (muestras normalizadas en [-1.0, 1.0]) a señal I/Q en banda base compleja (FM).
///
/// Utiliza modulación de frecuencia directa:
///   phase += 2 * PI * deviation * audio_sample / sample_rate
///   I = cos(phase)
///   Q = sin(phase)
pub fn fm_modulate(
    audio_samples: &[i16],
    audio_rate: u32,
    sdr_sample_rate: u32,
    max_deviation: f32,
) -> Vec<(f32, f32)> {
    if audio_samples.is_empty() {
        return Vec::new();
    }

    // Remuestrear audio de audio_rate a sdr_sample_rate
    let duration = audio_samples.len() as f64 / audio_rate as f64;
    let n_sdr_samples = (duration * sdr_sample_rate as f64).round() as usize;

    if n_sdr_samples == 0 {
        return Vec::new();
    }

    let mut iq_samples = Vec::with_capacity(n_sdr_samples);
    let mut phase: f32 = 0.0;
    let phase_step_coeff = 2.0 * PI * max_deviation / sdr_sample_rate as f32;

    let src_len = audio_samples.len();
    let ratio = (src_len - 1) as f64 / ((n_sdr_samples - 1).max(1) as f64);

    for j in 0..n_sdr_samples {
        let src_pos = j as f64 * ratio;
        let src_idx = src_pos.floor() as usize;
        let frac = (src_pos - src_idx as f64) as f32;

        let a1 = (audio_samples[src_idx] as f32) / 32768.0;
        let a2 = if src_idx + 1 < src_len {
            (audio_samples[src_idx + 1] as f32) / 32768.0
        } else {
            a1
        };
        let audio_val = a1 + frac * (a2 - a1);

        // Integrador de fase FM
        phase += phase_step_coeff * audio_val;
        if phase > PI {
            phase -= 2.0 * PI;
        } else if phase < -PI {
            phase += 2.0 * PI;
        }

        let i = phase.cos();
        let q = phase.sin();
        iq_samples.push((i, q));
    }

    iq_samples
}
