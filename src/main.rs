use clap::{Parser, ValueEnum};
use std::path::PathBuf;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum StdoutFormat {
    /// Muestras entrelazadas int16 LE (predeterminado, para GNU Radio / SatDump / SDR)
    Int16,
    /// Muestras entrelazadas int8 (para hackrf_transfer -t -)
    Int8,
    /// Muestras entrelazadas float32 LE (para GNU Radio / SoapySDR)
    Float32,
}

#[derive(Parser, Debug)]
#[command(
    name = "apt-encoder",
    author = "APT-Tx",
    version,
    about = "Codificador APT NOAA de alto rendimiento, modulador de audio AM y modulador FM I/Q en Rust"
)]
struct Args {
    /// Ruta de la Imagen A (Canal A)
    #[arg(short = 'a', long = "img-a", required = true)]
    img_a: PathBuf,

    /// Ruta de la Imagen B (Canal B)
    #[arg(short = 'b', long = "img-b", required = true)]
    img_b: PathBuf,

    /// Ruta de salida para la imagen APT generada (.png)
    #[arg(short = 'o', long = "out-img", default_value = "apt_encoded_image.png")]
    out_img: PathBuf,

    /// Ruta de salida para el archivo WAV de audio AM generado (.wav)
    #[arg(short = 'w', long = "out-wav", default_value = "apt_generated_audio.wav")]
    out_wav: PathBuf,

    /// Tasa de muestreo para el archivo de audio AM WAV (Hz)
    #[arg(short = 's', long = "sample-rate", default_value_t = 11025)]
    sample_rate: u32,

    /// Generar archivo WAV con señal I/Q modulada en FM (2 canales I/Q) para SDR
    #[arg(long = "out-iq-wav", value_name = "IQ_WAV_FILE")]
    out_iq_wav: Option<PathBuf>,

    /// Generar archivo binario RAW I/Q en float32
    #[arg(long = "out-iq-raw", value_name = "IQ_RAW_FILE")]
    out_iq_raw: Option<PathBuf>,

    /// Emitir muestras I/Q en bruto por stdout (para tubería a hackrf_transfer u otros SDRs)
    #[arg(long)]
    stdout: bool,

    /// Formato de muestras para la salida por stdout
    #[arg(long, value_enum, default_value = "int16")]
    stdout_format: StdoutFormat,

    /// Tasa de muestreo de la señal SDR I/Q en Hz (default: 288000)
    #[arg(long = "sdr-rate", default_value_t = 288000)]
    sdr_rate: u32,

    /// Desviación máxima de frecuencia FM en Hz (default: 17000)
    #[arg(long = "max-deviation", default_value_t = 17000.0)]
    max_deviation: f32,
}

fn main() {
    let args = Args::parse();

    if !args.stdout {
        eprintln!("==================================================");
        eprintln!("        APT Encoder, Audio & FM I/Q Modulator     ");
        eprintln!("==================================================");
        eprintln!("Canal A:           {}", args.img_a.display());
        eprintln!("Canal B:           {}", args.img_b.display());
        eprintln!("Salida Imagen APT: {}", args.out_img.display());
        eprintln!("Salida Audio WAV:  {}", args.out_wav.display());
        eprintln!("Tasa Audio AM:     {} Hz", args.sample_rate);
        if let Some(ref iq_wav) = args.out_iq_wav {
            eprintln!("Salida I/Q WAV:    {} ({} Hz)", iq_wav.display(), args.sdr_rate);
        }
        if let Some(ref iq_raw) = args.out_iq_raw {
            eprintln!("Salida I/Q RAW:    {} ({} Hz)", iq_raw.display(), args.sdr_rate);
        }
        if args.stdout {
            eprintln!("Streaming I/Q:     stdout ({:?}) a {} Hz", args.stdout_format, args.sdr_rate);
        }
        eprintln!("--------------------------------------------------");
    }

    let start_total = Instant::now();

    // 1. Preprocesamiento de imágenes
    if !args.stdout {
        eprintln!("[1/5] Preprocesando imágenes (ancho 909 px, escala de grises)...");
    }
    let t_pre = Instant::now();
    let mut img_a = match apt_encoder::load_and_preprocess_image(&args.img_a, apt_encoder::CHANNEL_WIDTH) {
        Ok(img) => img,
        Err(err) => {
            eprintln!("Error procesando Imagen A: {}", err);
            std::process::exit(1);
        }
    };

    let mut img_b = match apt_encoder::load_and_preprocess_image(&args.img_b, apt_encoder::CHANNEL_WIDTH) {
        Ok(img) => img,
        Err(err) => {
            eprintln!("Error procesando Imagen B: {}", err);
            std::process::exit(1);
        }
    };
    let pre_duration = t_pre.elapsed();
    if !args.stdout {
        eprintln!("      Preprocesamiento completado en {:.3} s", pre_duration.as_secs_f64());
    }

    // 2. Ajuste de altura
    let common_height = apt_encoder::crop_to_matching_height(&mut img_a, &mut img_b);
    if !args.stdout {
        eprintln!("      Dimensiones ajustadas: {} x {} px", apt_encoder::CHANNEL_WIDTH, common_height);
    }

    // 3. Codificación APT
    if !args.stdout {
        eprintln!("[2/5] Codificando a formato de trama APT NOAA (2080 px ancho)...");
    }
    let t_enc = Instant::now();
    let apt_img = apt_encoder::encode_apt(&img_a, &img_b);
    let enc_duration = t_enc.elapsed();
    let lps_enc = common_height as f64 / enc_duration.as_secs_f64();
    if !args.stdout {
        eprintln!(
            "      Codificación completada en {:.3} s ({:.2} líneas/s)",
            enc_duration.as_secs_f64(),
            lps_enc
        );
    }

    // Guardar imagen APT
    if !args.stdout {
        eprintln!("[3/5] Guardando imagen APT en {}...", args.out_img.display());
    }
    if let Err(err) = apt_img.save(&args.out_img) {
        eprintln!("Error guardando imagen APT: {}", err);
        std::process::exit(1);
    }

    // 4. Modulación de Audio AM
    if !args.stdout {
        eprintln!("[4/5] Modulando audio AM APT (portadora 2400 Hz, salida {} Hz)...", args.sample_rate);
    }
    let t_mod = Instant::now();
    let samples = apt_encoder::modulate_apt(&apt_img, args.sample_rate);
    let mod_duration = t_mod.elapsed();
    let audio_duration = 0.5 * (common_height as f64);
    let perf_ratio = audio_duration / mod_duration.as_secs_f64();

    if !args.stdout {
        eprintln!(
            "      Modulación AM completada en {:.3} s ({:.2}x tiempo real, audio: {:.2} s)",
            mod_duration.as_secs_f64(),
            perf_ratio,
            audio_duration
        );
    }

    if let Err(err) = apt_encoder::save_wav(&args.out_wav, &samples, args.sample_rate) {
        eprintln!("Error guardando archivo WAV AM: {}", err);
        std::process::exit(1);
    }

    // 5. Modulación FM I/Q para SDR si se solicitó salida I/Q
    let needs_iq = args.out_iq_wav.is_some() || args.out_iq_raw.is_some() || args.stdout;
    if needs_iq {
        if !args.stdout {
            eprintln!("[5/5] Modulando en FM a muestras I/Q (desviación: {:.1} kHz, tasa SDR: {} Hz)...", args.max_deviation / 1000.0, args.sdr_rate);
        }
        let t_fm = Instant::now();
        let iq_samples = apt_encoder::fm_modulate(&samples, args.sample_rate, args.sdr_rate, args.max_deviation);
        let fm_duration = t_fm.elapsed();
        if !args.stdout {
            eprintln!("      Modulación FM I/Q completada en {:.3} s ({} muestras I/Q)", fm_duration.as_secs_f64(), iq_samples.len());
        }

        if let Some(ref iq_wav_path) = args.out_iq_wav {
            if let Err(err) = apt_encoder::output::write_iq_wav(iq_wav_path, &iq_samples, args.sdr_rate) {
                eprintln!("Error guardando archivo I/Q WAV: {}", err);
                std::process::exit(1);
            }
        }

        if let Some(ref iq_raw_path) = args.out_iq_raw {
            if let Err(err) = apt_encoder::output::write_iq_raw_f32(iq_raw_path, &iq_samples, args.sdr_rate) {
                eprintln!("Error guardando archivo I/Q RAW: {}", err);
                std::process::exit(1);
            }
        }

        if args.stdout {
            let res = match args.stdout_format {
                StdoutFormat::Int16 => apt_encoder::output::write_iq_stdout_int16(&iq_samples),
                StdoutFormat::Int8 => apt_encoder::output::write_iq_stdout_int8(&iq_samples),
                StdoutFormat::Float32 => apt_encoder::output::write_iq_stdout_float32(&iq_samples),
            };
            if let Err(err) = res {
                eprintln!("Error escribiendo I/Q a stdout: {}", err);
                std::process::exit(1);
            }
        }
    }

    if !args.stdout {
        let total_duration = start_total.elapsed();
        eprintln!("--------------------------------------------------");
        eprintln!("Proceso finalizado exitosamente en {:.3} s.", total_duration.as_secs_f64());
        eprintln!("==================================================");
    }
}
