/// Módulo de salida para exportar señales I/Q
///
/// Soporta:
/// - Archivo WAV de 2 canales I/Q (16-bit PCM) compatible con SDR# / SDR++ / GNU Radio
/// - Archivo binario RAW I/Q (float32 o int16)
/// - Salida por stdout para tubería directa a SDRs (hackrf_transfer, etc.)
use hound::{SampleFormat, WavSpec, WavWriter};
use std::io::{self, Write};
use std::path::Path;

/// Escribe muestras I/Q en un archivo WAV de 2 canales (Canal 0 = I, Canal 1 = Q)
pub fn write_iq_wav(
    path: &Path,
    samples: &[(f32, f32)],
    sample_rate: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let spec = WavSpec {
        channels: 2,
        sample_rate,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };

    let mut writer = WavWriter::create(path, spec)?;

    for &(i_val, q_val) in samples {
        let i_sample = (i_val * 32767.0).clamp(-32768.0, 32767.0) as i16;
        let q_sample = (q_val * 32767.0).clamp(-32768.0, 32767.0) as i16;
        writer.write_sample(i_sample)?;
        writer.write_sample(q_sample)?;
    }

    writer.finalize()?;
    eprintln!(
        "Escribió {} muestras I/Q en {:?} ({:.2}s a {} Hz)",
        samples.len(),
        path,
        samples.len() as f32 / sample_rate as f32,
        sample_rate
    );

    Ok(())
}

/// Escribe muestras I/Q como archivo binario con float32 entrelazados [I0, Q0, I1, Q1, ...]
pub fn write_iq_raw_f32(
    path: &Path,
    samples: &[(f32, f32)],
    sample_rate: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::fs::File;

    let mut file = File::create(path)?;

    for &(i_val, q_val) in samples {
        file.write_all(&i_val.to_le_bytes())?;
        file.write_all(&q_val.to_le_bytes())?;
    }

    eprintln!(
        "Escribió {} muestras I/Q en {:?} (raw float32, {:.2}s a {} Hz)",
        samples.len(),
        path,
        samples.len() as f32 / sample_rate as f32,
        sample_rate
    );

    Ok(())
}

/// Escribe muestras I/Q como int16 o int8 en stdout para transmisión directa SDR
pub fn write_iq_stdout_int16(samples: &[(f32, f32)]) -> Result<(), Box<dyn std::error::Error>> {
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for &(i_val, q_val) in samples {
        let i_sample = (i_val * 32767.0).clamp(-32768.0, 32767.0) as i16;
        let q_sample = (q_val * 32767.0).clamp(-32768.0, 32767.0) as i16;
        out.write_all(&i_sample.to_le_bytes())?;
        out.write_all(&q_sample.to_le_bytes())?;
    }

    out.flush()?;
    Ok(())
}

pub fn write_iq_stdout_int8(samples: &[(f32, f32)]) -> Result<(), Box<dyn std::error::Error>> {
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for &(i_val, q_val) in samples {
        let i_sample = (i_val * 127.0).clamp(-128.0, 127.0) as i8;
        let q_sample = (q_val * 127.0).clamp(-128.0, 127.0) as i8;
        out.write_all(&[i_sample as u8, q_sample as u8])?;
    }

    out.flush()?;
    Ok(())
}

pub fn write_iq_stdout_float32(samples: &[(f32, f32)]) -> Result<(), Box<dyn std::error::Error>> {
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for &(i_val, q_val) in samples {
        out.write_all(&i_val.to_le_bytes())?;
        out.write_all(&q_val.to_le_bytes())?;
    }

    out.flush()?;
    Ok(())
}
