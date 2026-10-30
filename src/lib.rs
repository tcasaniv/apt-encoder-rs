pub mod fm_modulation;
pub mod output;

use image::{imageops, DynamicImage, GrayImage, ImageReader, Luma};
use std::f64::consts::PI;
use std::path::Path;

pub use fm_modulation::{fm_modulate, DEFAULT_FM_MAX_DEVIATION, DEFAULT_SDR_SAMPLE_RATE};

pub const APT_IMAGE_WIDTH: u32 = 2080;
pub const CHANNEL_WIDTH: u32 = 909;
pub const SYNC_A_BITS: &str = "000011001100110011001100110011000000000";
pub const SYNC_B_BITS: &str = "000011100111001110011100111001110011100";
pub const SPACE_PIXELS_LEN: usize = 47;
pub const TELEMETRY_PIXELS_LEN: usize = 45;
pub const CARRIER_FREQ: f64 = 2400.0;
pub const DEFAULT_SAMPLE_RATE: u32 = 11025;

/// Preprocesa una imagen (reescala a 909px de ancho con proporción y convierte a escala de grises).
pub fn preprocess_image(img: &DynamicImage, target_width: u32) -> GrayImage {
    let orig_w = img.width() as f64;
    let orig_h = img.height() as f64;
    let ratio = target_width as f64 / orig_w;
    let target_height = (orig_h * ratio).round().max(1.0) as u32;

    let resized = img.resize_exact(target_width, target_height, imageops::FilterType::Lanczos3);
    resized.into_luma8()
}

/// Abre y preprocesa una imagen desde disco.
pub fn load_and_preprocess_image<P: AsRef<Path>>(path: P, target_width: u32) -> Result<GrayImage, String> {
    let img = ImageReader::open(path)
        .map_err(|e| format!("Error abriendo imagen: {}", e))?
        .decode()
        .map_err(|e| format!("Error decodificando imagen: {}", e))?;
    Ok(preprocess_image(&img, target_width))
}

/// Recorta dos imágenes a la menor altura entre ambas.
pub fn crop_to_matching_height(img_a: &mut GrayImage, img_b: &mut GrayImage) -> u32 {
    let min_height = img_a.height().min(img_b.height());
    if img_a.height() > min_height {
        *img_a = imageops::crop_imm(img_a, 0, 0, img_a.width(), min_height).to_image();
    }
    if img_b.height() > min_height {
        *img_b = imageops::crop_imm(img_b, 0, 0, img_b.width(), min_height).to_image();
    }
    min_height
}

/// Codifica dos imágenes (canal A y canal B) en formato APT (2080 px ancho).
/// Las imágenes deben tener 909 px de ancho. Su altura se truncará a min(height_a, height_b).
pub fn encode_apt(img_a: &GrayImage, img_b: &GrayImage) -> GrayImage {
    let height = img_a.height().min(img_b.height());
    let mut apt_image = GrayImage::new(APT_IMAGE_WIDTH, height);

    // Precalcular bits de sincro
    let sync_a_pixels: Vec<u8> = SYNC_A_BITS
        .chars()
        .map(|c| if c == '1' { 255 } else { 0 })
        .collect();
    let sync_b_pixels: Vec<u8> = SYNC_B_BITS
        .chars()
        .map(|c| if c == '1' { 255 } else { 0 })
        .collect();

    // Espacios espaciales estándar
    let space_black = vec![0u8; SPACE_PIXELS_LEN];
    let space_white = vec![255u8; SPACE_PIXELS_LEN];

    for line in 0..height {
        let minute_marker = (line % 120) == 0;
        let telemetry_block = (line / 8) % 16;

        let block_color: u8 = if telemetry_block < 8 {
            (32 * telemetry_block) as u8
        } else if telemetry_block == 8 {
            0
        } else {
            128
        };
        let telemetry_pixels = vec![block_color; TELEMETRY_PIXELS_LEN];

        let space_a = if minute_marker { &space_white } else { &space_black };
        let space_b = if minute_marker { &space_black } else { &space_white };

        let mut row = Vec::with_capacity(APT_IMAGE_WIDTH as usize);
        row.extend_from_slice(&sync_a_pixels);
        row.extend_from_slice(space_a);
        
        // Video A
        for x in 0..CHANNEL_WIDTH {
            row.push(img_a.get_pixel(x, line)[0]);
        }
        row.extend_from_slice(&telemetry_pixels);

        row.extend_from_slice(&sync_b_pixels);
        row.extend_from_slice(space_b);

        // Video B
        for x in 0..CHANNEL_WIDTH {
            row.push(img_b.get_pixel(x, line)[0]);
        }
        row.extend_from_slice(&telemetry_pixels);

        for (x, &val) in row.iter().enumerate() {
            apt_image.put_pixel(x as u32, line, Luma([val]));
        }
    }

    apt_image
}

/// Modula una imagen APT a muestras PCM de audio AM en 16 bits (i16).
/// Sigue la especificación NOAA APT:
/// - Portadora de 2400 Hz
/// - 2 líneas por segundo (0.5 s por línea)
/// - Salida remuestreada a sample_rate_out (default 11025 Hz).
pub fn modulate_apt(apt_image: &GrayImage, sample_rate_out: u32) -> Vec<i16> {
    let width = apt_image.width() as usize;
    let height = apt_image.height() as usize;
    let duration_audio = 0.5 * (height as f64);

    let internal_sample_rate = (width * 20) as f64; // 2080 * 20 = 41600 Hz
    let n_samples = (duration_audio * internal_sample_rate) as usize;

    let num_image_samples = width * height;
    if num_image_samples == 0 || n_samples == 0 {
        return Vec::new();
    }

    let scale = n_samples / num_image_samples;

    // Buffer temporal interno
    let mut modulated_internal = Vec::with_capacity(n_samples);
    let step = 2.0 * PI * CARRIER_FREQ / internal_sample_rate;

    // Aplanar pixeles
    let raw_pixels = apt_image.as_raw();

    for i in 0..n_samples {
        let pixel_idx = (i / scale).min(num_image_samples - 1);
        let pixel_val = (raw_pixels[pixel_idx] as f64) / 255.0;

        let carrier = 1023.0 * (step * (i as f64)).sin();
        let sample = carrier * pixel_val;
        modulated_internal.push(sample);
    }

    // Remuestreo a sample_rate_out
    let n_samples_out = (sample_rate_out as f64 * duration_audio).round() as usize;
    if n_samples_out == 0 {
        return Vec::new();
    }

    let mut output = Vec::with_capacity(n_samples_out);
    let ratio = (n_samples - 1) as f64 / ((n_samples_out - 1).max(1) as f64);

    for j in 0..n_samples_out {
        let src_pos = j as f64 * ratio;
        let src_idx = src_pos.floor() as usize;
        let frac = src_pos - src_idx as f64;

        let s1 = modulated_internal[src_idx];
        let s2 = if src_idx + 1 < n_samples {
            modulated_internal[src_idx + 1]
        } else {
            s1
        };

        // Interpolación lineal
        let interpolated = s1 + frac * (s2 - s1);
        let val_i16 = interpolated.round().clamp(i16::MIN as f64, i16::MAX as f64) as i16;
        output.push(val_i16);
    }

    output
}

/// Guarda muestras de audio en formato WAV mono PCM de 16 bits.
pub fn save_wav<P: AsRef<Path>>(path: P, samples: &[i16], sample_rate: u32) -> Result<(), String> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut writer = hound::WavWriter::create(path, spec)
        .map_err(|e| format!("Error creando archivo WAV: {}", e))?;

    for &sample in samples {
        writer.write_sample(sample)
            .map_err(|e| format!("Error escribiendo muestra WAV: {}", e))?;
    }

    writer.finalize().map_err(|e| format!("Error finalizando WAV: {}", e))?;
    Ok(())
}

/// Pipeline completo APT: Carga 2 imágenes, preprocesa a 909px, recorta a menor altura, codifica imagen APT y genera WAV.
pub fn process_apt_pipeline<P: AsRef<Path>>(
    img_a_path: P,
    img_b_path: P,
    output_apt_image_path: Option<P>,
    output_wav_path: Option<P>,
    sample_rate: u32,
) -> Result<(GrayImage, Vec<i16>), String> {
    let mut preproc_a = load_and_preprocess_image(img_a_path, CHANNEL_WIDTH)?;
    let mut preproc_b = load_and_preprocess_image(img_b_path, CHANNEL_WIDTH)?;

    crop_to_matching_height(&mut preproc_a, &mut preproc_b);

    let apt_img = encode_apt(&preproc_a, &preproc_b);

    if let Some(img_out) = output_apt_image_path {
        apt_img.save(img_out).map_err(|e| format!("Error guardando imagen APT: {}", e))?;
    }

    let samples = modulate_apt(&apt_img, sample_rate);

    if let Some(wav_out) = output_wav_path {
        save_wav(wav_out, &samples, sample_rate)?;
    }

    Ok((apt_img, samples))
}

/// Pipeline APT con modulación FM para SDR (genera muestras I/Q y opcionalmente archivos WAV I/Q / RAW)
pub fn process_apt_to_iq<P: AsRef<Path>>(
    img_a_path: P,
    img_b_path: P,
    output_apt_image_path: Option<P>,
    output_audio_wav_path: Option<P>,
    output_iq_wav_path: Option<P>,
    audio_sample_rate: u32,
    sdr_sample_rate: u32,
    max_deviation: f32,
) -> Result<Vec<(f32, f32)>, Box<dyn std::error::Error>> {
    let (_apt_img, audio_samples) = process_apt_pipeline(
        img_a_path,
        img_b_path,
        output_apt_image_path,
        output_audio_wav_path,
        audio_sample_rate,
    ).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

    let iq_samples = fm_modulate(
        &audio_samples,
        audio_sample_rate,
        sdr_sample_rate,
        max_deviation,
    );

    if let Some(ref iq_wav) = output_iq_wav_path {
        output::write_iq_wav(iq_wav.as_ref(), &iq_samples, sdr_sample_rate)?;
    }

    Ok(iq_samples)
}

// -------------------------------------------------------------
// Interfaz C-ABI (para librerías dinámicas .dll / .so / FFI C)
// -------------------------------------------------------------
use std::ffi::CStr;
use std::os::raw::c_char;

/// C-ABI entry point to process APT image files into APT composite image and AM audio.
///
/// # Safety
///
/// The caller must ensure that `img_a_path` and `img_b_path` are non-null, valid C strings.
/// If `out_apt_image_path` or `out_wav_path` are non-null, they must point to valid C strings.
#[no_mangle]
pub unsafe extern "C" fn apt_process_files(
    img_a_path: *const c_char,
    img_b_path: *const c_char,
    out_apt_image_path: *const c_char,
    out_wav_path: *const c_char,
    sample_rate: u32,
) -> i32 {
    if img_a_path.is_null() || img_b_path.is_null() {
        return -1;
    }

    let c_str_a = match CStr::from_ptr(img_a_path).to_str() {
        Ok(s) => s,
        Err(_) => return -2,
    };
    let c_str_b = match CStr::from_ptr(img_b_path).to_str() {
        Ok(s) => s,
        Err(_) => return -2,
    };

    let out_img = if !out_apt_image_path.is_null() {
        CStr::from_ptr(out_apt_image_path).to_str().ok()
    } else {
        None
    };

    let out_wav = if !out_wav_path.is_null() {
        CStr::from_ptr(out_wav_path).to_str().ok()
    } else {
        None
    };

    let sr = if sample_rate == 0 { DEFAULT_SAMPLE_RATE } else { sample_rate };

    match process_apt_pipeline(c_str_a, c_str_b, out_img, out_wav, sr) {
        Ok(_) => 0,
        Err(_) => -3,
    }
}

/// C-ABI entry point to process APT image files directly into FM-modulated I/Q baseband audio.
///
/// # Safety
///
/// The caller must ensure that `img_a_path` and `img_b_path` are non-null, valid C strings.
/// If `out_iq_wav_path` is non-null, it must point to a valid C string.
#[no_mangle]
pub unsafe extern "C" fn apt_process_to_iq(
    img_a_path: *const c_char,
    img_b_path: *const c_char,
    out_iq_wav_path: *const c_char,
    sdr_sample_rate: u32,
    max_deviation: f32,
) -> i32 {
    if img_a_path.is_null() || img_b_path.is_null() {
        return -1;
    }

    let c_str_a = match CStr::from_ptr(img_a_path).to_str() {
        Ok(s) => s,
        Err(_) => return -2,
    };
    let c_str_b = match CStr::from_ptr(img_b_path).to_str() {
        Ok(s) => s,
        Err(_) => return -2,
    };

    let out_iq_wav = if !out_iq_wav_path.is_null() {
        CStr::from_ptr(out_iq_wav_path).to_str().ok()
    } else {
        None
    };

    let sdr_sr = if sdr_sample_rate == 0 { DEFAULT_SDR_SAMPLE_RATE } else { sdr_sample_rate };
    let dev = if max_deviation <= 0.0 { DEFAULT_FM_MAX_DEVIATION } else { max_deviation };

    match process_apt_to_iq(
        c_str_a,
        c_str_b,
        None::<&str>,
        None::<&str>,
        out_iq_wav,
        DEFAULT_SAMPLE_RATE,
        sdr_sr,
        dev,
    ) {
        Ok(_) => 0,
        Err(_) => -3,
    }
}

// -------------------------------------------------------------
// Interfaz WebAssembly (wasm-bindgen)
// -------------------------------------------------------------
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub struct AptWasmResult {
    width: u32,
    height: u32,
    image_data: Vec<u8>,
    audio_samples: Vec<i16>,
    iq_samples_interleaved: Vec<f32>,
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl AptWasmResult {
    #[wasm_bindgen(getter)]
    pub fn width(&self) -> u32 {
        self.width
    }

    #[wasm_bindgen(getter)]
    pub fn height(&self) -> u32 {
        self.height
    }

    #[wasm_bindgen(getter)]
    pub fn image_data(&self) -> Vec<u8> {
        self.image_data.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn audio_samples(&self) -> Vec<i16> {
        self.audio_samples.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn iq_samples(&self) -> Vec<f32> {
        self.iq_samples_interleaved.clone()
    }
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn process_apt_wasm(
    img_a_bytes: &[u8],
    img_b_bytes: &[u8],
    sample_rate: Option<u32>,
    sdr_sample_rate: Option<u32>,
    max_deviation: Option<f32>,
) -> Result<AptWasmResult, JsValue> {
    let img_a = image::load_from_memory(img_a_bytes)
        .map_err(|e| JsValue::from_str(&format!("Error decodificando imagen A: {}", e)))?;
    let img_b = image::load_from_memory(img_b_bytes)
        .map_err(|e| JsValue::from_str(&format!("Error decodificando imagen B: {}", e)))?;

    let mut preproc_a = preprocess_image(&img_a, CHANNEL_WIDTH);
    let mut preproc_b = preprocess_image(&img_b, CHANNEL_WIDTH);

    let height = crop_to_matching_height(&mut preproc_a, &mut preproc_b);
    let apt_img = encode_apt(&preproc_a, &preproc_b);

    let sr = sample_rate.unwrap_or(DEFAULT_SAMPLE_RATE);
    let samples = modulate_apt(&apt_img, sr);

    let sdr_sr = sdr_sample_rate.unwrap_or(DEFAULT_SDR_SAMPLE_RATE);
    let dev = max_deviation.unwrap_or(DEFAULT_FM_MAX_DEVIATION);
    let iq = fm_modulate(&samples, sr, sdr_sr, dev);

    let mut interleaved = Vec::with_capacity(iq.len() * 2);
    for (i, q) in iq {
        interleaved.push(i);
        interleaved.push(q);
    }

    Ok(AptWasmResult {
        width: APT_IMAGE_WIDTH,
        height,
        image_data: apt_img.into_raw(),
        audio_samples: samples,
        iq_samples_interleaved: interleaved,
    })
}
