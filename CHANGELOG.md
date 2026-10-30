# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-10-30

### Added
- High-performance NOAA APT (Automatic Picture Transmission) image processor and frame builder (2080 pixels per line).
- Dual-channel composition (Channel A and Channel B) with automatic aspect ratio preservation and min-height synchronization.
- Sync pulses (Sync A and Sync B), standard minute markers, and telemetry wedge generation.
- AM audio modulator with configurable 2400 Hz subcarrier and 16-bit PCM WAV output.
- Continuous-phase FM baseband I/Q modulator for software-defined radios (SDR).
- Multi-target compilation support:
  - Standalone command-line interface (`apt-cli`).
  - Native Rust crate (`apt_encoder`).
  - WebAssembly module (`wasm32-unknown-unknown` with `wasm-bindgen`).
  - C-compatible dynamic library (`cdylib` / `.dll` / `.so` / `.dylib`).
- Real-time stdout streaming compatible with HackRF and SDR tools (`int8`, `int16`, `float32`).
- Comprehensive unit and integration test suite.
