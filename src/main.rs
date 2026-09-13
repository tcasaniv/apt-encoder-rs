use clap::Parser;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Parser, Debug)]
#[command(
    name = "apt-encoder",
    author = "APT-Tx",
    version,
    about = "Codificador APT NOAA de alto rendimiento y modulador de audio WAV en Rust"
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

    /// Ruta de salida para el archivo WAV generado (.wav)
    #[arg(short = 'w', long = "out-wav", default_value = "apt_generated_audio.wav")]
    out_wav: PathBuf,

    /// Tasa de muestreo para el archivo de audio WAV (Hz)
    #[arg(short = 's', long = "sample-rate", default_value_t = 11025)]
    sample_rate: u32,
}

fn main() {
    let args = Args::parse();

    println!("==================================================");
    println!("             APT Encoder & Audio Modulator        ");
    println!("==================================================");
    println!("Canal A:      {}", args.img_a.display());
    println!("Canal B:      {}", args.img_b.display());
    println!("Salida Imagen APT: {}", args.out_img.display());
    println!("Salida Audio WAV:  {}", args.out_wav.display());
    println!("Tasa de Muestreo:  {} Hz", args.sample_rate);
    println!("--------------------------------------------------");

    let start_total = Instant::now();

    // 1. Preprocesamiento de imágenes
    println!("[1/4] Preprocesando imágenes (ancho 909 px, escala de grises)...");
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
    println!("      Preprocesamiento completado en {:.3} s", pre_duration.as_secs_f64());

    // 2. Ajuste de altura
    let common_height = apt_encoder::crop_to_matching_height(&mut img_a, &mut img_b);
    println!("      Dimensiones ajustadas: {} x {} px", apt_encoder::CHANNEL_WIDTH, common_height);

    // 3. Codificación APT
    println!("[2/4] Codificando a formato de trama APT NOAA (2080 px ancho)...");
    let t_enc = Instant::now();
    let apt_img = apt_encoder::encode_apt(&img_a, &img_b);
    let enc_duration = t_enc.elapsed();
    let lps_enc = common_height as f64 / enc_duration.as_secs_f64();
    println!(
        "      Codificación completada en {:.3} s ({:.2} líneas/s)",
        enc_duration.as_secs_f64(),
        lps_enc
    );

    // Guardar imagen APT
    println!("[3/4] Guardando imagen APT en {}...", args.out_img.display());
    if let Err(err) = apt_img.save(&args.out_img) {
        eprintln!("Error guardando imagen APT: {}", err);
        std::process::exit(1);
    }

    // 4. Modulación de Audio
    println!("[4/4] Modulando audio AM APT (portadora 2400 Hz, salida {} Hz)...", args.sample_rate);
    let t_mod = Instant::now();
    let samples = apt_encoder::modulate_apt(&apt_img, args.sample_rate);
    let mod_duration = t_mod.elapsed();
    let audio_duration = 0.5 * (common_height as f64);
    let perf_ratio = audio_duration / mod_duration.as_secs_f64();

    println!(
        "      Modulación completada en {:.3} s ({:.2}x tiempo real, audio: {:.2} s)",
        mod_duration.as_secs_f64(),
        perf_ratio,
        audio_duration
    );

    if let Err(err) = apt_encoder::save_wav(&args.out_wav, &samples, args.sample_rate) {
        eprintln!("Error guardando archivo WAV: {}", err);
        std::process::exit(1);
    }

    let total_duration = start_total.elapsed();
    println!("--------------------------------------------------");
    println!("Proceso finalizado exitosamente en {:.3} s.", total_duration.as_secs_f64());
    println!("==================================================");
}
