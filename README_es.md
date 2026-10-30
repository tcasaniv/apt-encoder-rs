# apt-encoder-rs 🛰️📡🦀

Leer esto en: [English](README.md) | [Español](README_es.md)

[![Crates.io](https://img.shields.io/crates/v/apt-encoder.svg)](https://crates.io/crates/apt-encoder)
[![Docs.rs](https://docs.rs/apt-encoder/badge.svg)](https://docs.rs/apt-encoder)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![CI](https://github.com/tcasaniv/apt-encoder-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/tcasaniv/apt-encoder-rs/actions/workflows/ci.yml)

Codificador **NOAA APT** (*Automatic Picture Transmission*), modulador de audio AM y **modulador FM I/Q en banda base** de ultra alto rendimiento implementado en **Rust**.

Inspirado en la suite [APT-Tx](https://github.com/tcasaniv/APT-Tx), este proyecto traslada todo el procesamiento intensivo de imagen y modulación DSP de Python/NumPy/SciPy/GNU Radio a código nativo en Rust con soporte multi-objetivo:

- 🚀 **CLI independiente nativo**: Ejecutable de línea de comandos para codificar imagen APT, generar audio WAV AM, exportar señales I/Q (WAV / RAW) o hacer streaming en tiempo real vía stdout hacia transmisores SDR como HackRF.
- 📦 **Crate Rust nativo (`lib`)**: Para integrar directamente como dependencia en aplicaciones Rust.
- 🌐 **WebAssembly (`wasm32-unknown-unknown`)**: Para navegadores y entornos serverless vía `wasm-bindgen`.
- 🔌 **Librería dinámica C (`cdylib` / `.dll` / `.so` / `.dylib`)**: Para llamadas FFI desde Python (`ctypes`/`cffi`), C, C++, Go o C#.

---

## ⚙️ Especificaciones APT y FM SDR Implementadas

1. **Preprocesamiento de Imagen:**
   - Reescalado bicúbico / Lanczos a **909 px** de ancho manteniendo la relación de aspecto.
   - Conversión a escala de grises (Luma 8-bit).
   - Recorte automático de ambas imágenes a la **menor altura** entre ambas ($H_{\text{APT}} = \min(H_A, H_B)$).

2. **Estructura de Trama APT (2080 px ancho por línea):**
   - **Sync A**: 39 píxeles (`000011001100110011001100110011000000000`)
   - **Espacio A**: 47 píxeles (0/negro estándar; 255/blanco en marcador de minuto cada 120 líneas)
   - **Canal A (Video)**: 909 píxeles
   - **Telemetría A**: 45 píxeles (ciclo de 16 pasos cada 8 líneas)
   - **Sync B**: 39 píxeles (`000011100111001110011100111001110011100`)
   - **Espacio B**: 47 píxeles (255/blanco estándar; 0/negro en marcador de minuto cada 120 líneas)
   - **Canal B (Video)**: 909 píxeles
   - **Telemetría B**: 45 píxeles

3. **Modulación de Audio AM:**
   - Portadora senoidal a **2400 Hz**.
   - Tasa de transmisión APT: **2 líneas por segundo** (0.5 s por línea de imagen).
   - Frecuencia de muestreo configurable (predeterminada: **11025 Hz**, PCM 16-bit mono WAV).

4. **Modulación FM y Generación de Señal I/Q para SDR:**
   - Modulación analógica de frecuencia (FM) en banda base compleja:
     $$I(t) = \cos(\phi(t)), \quad Q(t) = \sin(\phi(t))$$
   - Desviación máxima configurable (típica NOAA APT: **17 kHz**).
   - Tasa de muestreo SDR configurable (predeterminada: **288 kHz**, compatible con 1 MHz, 2.4 MHz, etc.).
   - Formatos de salida SDR:
     - Archivo WAV de 2 canales I/Q (16-bit PCM).
     - Archivo binario RAW float32 interleaved.
     - Streaming directo a tubería estándar (`stdout`) en `int8` (HackRF), `int16` o `float32`.

---

## 🛠️ Instalación y Compilación

### Requisitos previos
- [Rust & Cargo](https://rustup.rs/) (versión 1.70 o superior)

### 1. Compilar Ejecutable CLI y Librería Nativa Dinámica
```bash
cargo build --release
```
Artefactos generados en `target/release/`:
- **CLI:** `apt-cli` (o `apt-cli.exe` en Windows)
- **Librería Dinámica C:** `apt_encoder.dll` (Windows), `libapt_encoder.so` (Linux) o `libapt_encoder.dylib` (macOS)

### 2. Compilar para WebAssembly
```bash
rustup target add wasm32-unknown-unknown
cargo build --lib --target wasm32-unknown-unknown --features wasm --release
```

---

## 🖥️ Uso como CLI

### Modo Estándar (Imagen APT + Audio AM)
```bash
apt-cli --img-a canal_a.png --img-b canal_b.jpg --out-img apt.png --out-wav apt_audio.wav
```

### Generar Señal I/Q modulada en FM para SDR
```bash
# Guardar archivo WAV I/Q de 2 canales (288 kHz)
apt-cli --img-a canal_a.png --img-b canal_b.jpg --out-iq-wav apt_iq.wav --sdr-rate 288000

# Guardar archivo binario RAW I/Q float32
apt-cli --img-a canal_a.png --img-b canal_b.jpg --out-iq-raw apt_iq.raw --sdr-rate 288000
```

### Streaming directo a SDR (HackRF) por tubería stdout
```bash
apt-cli --img-a canal_a.png --img-b canal_b.jpg --stdout --stdout-format int8 --sdr-rate 288000 \
  | hackrf_transfer -t - -f 137100000 -s 288000 -a 1 -x 32
```

---

## 🦀 Uso como Librería Nativa en Rust

Agrega la dependencia en tu `Cargo.toml`:
```toml
[dependencies]
apt-encoder = "0.1"
```

Ejemplo de código:
```rust
use apt_encoder::{process_apt_to_iq, DEFAULT_SAMPLE_RATE, DEFAULT_SDR_SAMPLE_RATE, DEFAULT_FM_MAX_DEVIATION};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let iq_samples = process_apt_to_iq(
        "canal_a.jpg",
        "canal_b.png",
        Some("apt.png"),
        Some("apt_audio.wav"),
        Some("apt_iq.wav"),
        DEFAULT_SAMPLE_RATE,
        DEFAULT_SDR_SAMPLE_RATE,
        DEFAULT_FM_MAX_DEVIATION,
    )?;

    println!("Muestras I/Q generadas: {}", iq_samples.len());
    Ok(())
}
```

---

## 🔌 Uso desde C / C++ / Python (FFI Dinámica)

Firma expuesta C-ABI:
```c
int32_t apt_process_to_iq(
    const char* img_a_path,
    const char* img_b_path,
    const char* out_iq_wav_path,
    uint32_t sdr_sample_rate,
    float max_deviation
);
```

Ejemplo en **Python** con `ctypes`:
```python
import ctypes

lib = ctypes.CDLL("./target/release/libapt_encoder.so") # o apt_encoder.dll en Windows
lib.apt_process_to_iq.argtypes = [
    ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint32, ctypes.c_float
]
lib.apt_process_to_iq.restype = ctypes.c_int32

ret = lib.apt_process_to_iq(b"a.png", b"b.png", b"apt_iq.wav", 288000, 17000.0)
assert ret == 0, "Error modulando APT a FM I/Q"
```

---

## 🧪 Pruebas Automatizadas

```bash
cargo test
```

---

## 👤 Autor

**Terry Joel Casani Valencia**
- GitHub: [@tcasaniv](https://github.com/tcasaniv)

---

## 📄 Licencia

Este proyecto está bajo la licencia **GPL-3.0-or-later**. Consulta el archivo [LICENSE](LICENSE) para más detalles.
