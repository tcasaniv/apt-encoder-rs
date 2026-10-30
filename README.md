# apt-encoder-rs 🛰️📡🦀

Read this in: [English](README.md) | [Español](README_es.md)

[![Crates.io](https://img.shields.io/crates/v/apt-encoder.svg)](https://crates.io/crates/apt-encoder)
[![Docs.rs](https://docs.rs/apt-encoder/badge.svg)](https://docs.rs/apt-encoder)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![CI](https://github.com/tcasaniv/apt-encoder-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/tcasaniv/apt-encoder-rs/actions/workflows/ci.yml)

Ultra high-performance **NOAA APT** (*Automatic Picture Transmission*) encoder, AM audio modulator, and baseband **FM I/Q signal synthesizer** implemented in **Rust**.

Inspired by the [APT-Tx](https://github.com/tcasaniv/APT-Tx) transmission suite, this project offloads compute-heavy satellite image processing and DSP modulation routines from Python/GNU Radio to native Rust code with first-class multi-target support:

- 🚀 **Standalone Native CLI (`apt-cli`)**: Command-line tool to encode images, generate standard AM WAV audio, export baseband I/Q signals, or stream in real-time via stdout to SDR hardware like HackRF.
- 📦 **Native Rust Crate (`apt_encoder`)**: Pure Rust library ready to integrate into your crates.
- 🌐 **WebAssembly (`wasm32-unknown-unknown`)**: Seamless browser and serverless execution via `wasm-bindgen`.
- 🔌 **Dynamic C Library (`cdylib` / `.dll` / `.so` / `.dylib`)**: C-ABI FFI interface for Python (`ctypes`/`cffi`), C, C++, Go, and C#.

---

## ⚙️ Features & Technical Specifications

1. **Image Preprocessing:**
   - High-quality bicubic / Lanczos resampling to NOAA's nominal **909 px** per channel width while preserving aspect ratios.
   - Grayscale conversion (8-bit Luma).
   - Automatic synchronized height clipping to the minimum height ($H_{\text{APT}} = \min(H_A, H_B)$).

2. **APT Frame Structure (2080 px width per line):**
   - **Sync A**: 39 pixels (`000011001100110011001100110011000000000`)
   - **Space A**: 47 pixels (black baseline; white minute marker pulse every 120 lines)
   - **Channel A (Video)**: 909 pixels
   - **Telemetry A**: 45 pixels (16-step calibration wedge sequence every 8 lines)
   - **Sync B**: 39 pixels (`000011100111001110011100111001110011100`)
   - **Space B**: 47 pixels (white baseline; black minute marker pulse every 120 lines)
   - **Channel B (Video)**: 909 pixels
   - **Telemetry B**: 45 pixels

3. **AM Audio Modulation:**
   - Sine subcarrier at **2400 Hz**.
   - APT transmission rate: **2 lines per second** (0.5 s per video line).
   - Configurable audio sample rate (default: **11025 Hz**, PCM 16-bit mono WAV).

4. **Continuous-Phase FM Baseband I/Q Modulation:**
   - Complex baseband quadrature signal:
     $$I(t) = \cos(\phi(t)), \quad Q(t) = \sin(\phi(t))$$
   - Configurable maximum frequency deviation (standard NOAA APT: **17 kHz**).
   - Configurable SDR sample rate (default: **288 kHz**, compatible with 1 MHz, 2 MSPS, etc.).
   - Multiple SDR output formats:
     - 2-channel stereo WAV I/Q file (16-bit PCM).
     - Raw interleaved float32 binary file.
     - Direct stdout streaming for piping into SDR transmitters (`int8` HackRF, `int16`, `float32`).

---

## 🛠️ Installation & Building

### Prerequisites
- [Rust & Cargo](https://rustup.rs/) (version 1.70 or later)

### 1. Build CLI and Dynamic C Library
```bash
cargo build --release
```
Artifacts located in `target/release/`:
- **CLI:** `apt-cli` (or `apt-cli.exe` on Windows)
- **Shared C Library:** `apt_encoder.dll` (Windows), `libapt_encoder.so` (Linux), or `libapt_encoder.dylib` (macOS)

### 2. Build for WebAssembly
```bash
rustup target add wasm32-unknown-unknown
cargo build --lib --target wasm32-unknown-unknown --features wasm --release
```

---

## 🖥️ CLI Usage

### Standard Mode (Composite APT Image + AM Audio)
```bash
apt-cli --img-a channel_a.png --img-b channel_b.jpg --out-img apt.png --out-wav apt_audio.wav
```

### Synthesize FM I/Q Baseband for SDR
```bash
# Save to 2-channel stereo WAV I/Q (288 kHz)
apt-cli --img-a channel_a.png --img-b channel_b.jpg --out-iq-wav apt_iq.wav --sdr-rate 288000

# Save to raw interleaved float32 binary file
apt-cli --img-a channel_a.png --img-b channel_b.jpg --out-iq-raw apt_iq.raw --sdr-rate 288000
```

### Direct Streaming to HackRF via stdout Pipe
```bash
apt-cli --img-a channel_a.png --img-b channel_b.jpg --stdout --stdout-format int8 --sdr-rate 288000 \
  | hackrf_transfer -t - -f 137100000 -s 288000 -a 1 -x 32
```

---

## 🦀 Using as a Rust Crate

Add to your `Cargo.toml`:
```toml
[dependencies]
apt-encoder = "0.1"
```

Rust usage example:
```rust
use apt_encoder::{process_apt_to_iq, DEFAULT_SAMPLE_RATE, DEFAULT_SDR_SAMPLE_RATE, DEFAULT_FM_MAX_DEVIATION};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let iq_samples = process_apt_to_iq(
        "channel_a.jpg",
        "channel_b.png",
        Some("apt.png"),
        Some("apt_audio.wav"),
        Some("apt_iq.wav"),
        DEFAULT_SAMPLE_RATE,
        DEFAULT_SDR_SAMPLE_RATE,
        DEFAULT_FM_MAX_DEVIATION,
    )?;

    println!("Synthesized {} complex I/Q samples", iq_samples.len());
    Ok(())
}
```

---

## 🔌 C / C++ / Python Integration (FFI)

Exported C-ABI function signature:
```c
int32_t apt_process_to_iq(
    const char* img_a_path,
    const char* img_b_path,
    const char* out_iq_wav_path,
    uint32_t sdr_sample_rate,
    float max_deviation
);
```

Python call with `ctypes`:
```python
import ctypes

lib = ctypes.CDLL("./target/release/libapt_encoder.so") # or apt_encoder.dll on Windows
lib.apt_process_to_iq.argtypes = [
    ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint32, ctypes.c_float
]
lib.apt_process_to_iq.restype = ctypes.c_int32

res = lib.apt_process_to_iq(b"a.png", b"b.png", b"apt_iq.wav", 288000, 17000.0)
assert res == 0, "Failed to modulate APT to FM I/Q"
```

---

## 🧪 Running Tests

```bash
cargo test
```

---

## 👤 Author

**Terry Joel Casani Valencia**
- GitHub: [@tcasaniv](https://github.com/tcasaniv)

---

## 📄 License

This project is licensed under the **GNU General Public License v3.0 or later** ([GPL-3.0-or-later](LICENSE)).
