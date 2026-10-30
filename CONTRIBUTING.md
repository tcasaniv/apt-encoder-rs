# Contributing to apt-encoder-rs

Thank you for your interest in contributing to `apt-encoder-rs`! We welcome bug reports, feature requests, documentation improvements, and code contributions.

---

## 🛠️ Development Setup

Make sure you have a modern Rust toolchain installed (1.70 or newer):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

To work with WebAssembly targets:
```bash
rustup target add wasm32-unknown-unknown
```

---

## 🧪 Testing & Verification

Before submitting a Pull Request, please ensure all checks pass:

1. **Run Unit and Integration Tests**:
   ```bash
   cargo test
   ```

2. **Check Code Formatting**:
   ```bash
   cargo fmt -- --check
   ```

3. **Run Clippy Linter**:
   ```bash
   cargo clippy --all-targets -- -D warnings
   ```

4. **Verify Documentation**:
   ```bash
   cargo doc --no-deps
   ```

5. **Test WebAssembly Build**:
   ```bash
   cargo build --lib --target wasm32-unknown-unknown --features wasm
   ```

---

## 📥 Submitting Changes

1. Fork the repository and create your feature branch: `git checkout -b feature/my-new-feature`.
2. Commit your changes with clear, descriptive commit messages.
3. Push to your branch: `git push origin feature/my-new-feature`.
4. Open a Pull Request pointing to the main branch.

---

## 📄 License

By contributing to `apt-encoder-rs`, you agree that your contributions will be licensed under the project's [GNU General Public License v3.0 or later (GPL-3.0-or-later)](LICENSE).
