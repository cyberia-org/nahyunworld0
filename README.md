# ✈️ Nahyunworld 나현월드 (`@nahyunworld0`) — Rust + WebAssembly Landing Page

A fast, zero-CDN creator landing page for **Nahyunworld 나현월드** ([YouTube `@nahyunworld0`](https://youtube.com/@nahyunworld0)) — South Korean nurse & IRL streamer — built with **Rust + WebAssembly (`wasm-bindgen`)** under [`cyberia-org`](https://github.com/cyberia-org).

- **Live Site**: https://cyberia-org.github.io/nahyunworld0/
- **COCOMO II.2000 Web Report**: https://cyberia-org.github.io/nahyunworld0/cocomo.html
- **COCOMO II.2000 Markdown Report**: [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md)
- **Repository**: https://github.com/cyberia-org/nahyunworld0

## Architecture

- `crates/nahyunworld0-core`: Pure-Rust, zero-dependency core crate powering IRL clip/VOD filtering, search, watchlist duration calculation, channel metadata, and the IRL Passport prompt generator.
- `crates/nahyunworld0-wasm`: Lightweight `wasm-bindgen` bindings compiled to `wasm32-unknown-unknown` via `wasm-pack`.
- `web/`: Self-contained static HTML5 + CSS3 + ES module frontend (`index.html`, `styles.css`, `app.js`, `cocomo.html`).
- `docs/`: Engineering documentation (`COCOMO-2000-REPORT.md`).

## Local Checks & Build

```bash
# Run formatting, clippy, and unit tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Build WASM bundle (requires wasm-pack & wasm32-unknown-unknown target)
wasm-pack build crates/nahyunworld0-wasm --release --target web --out-dir ../../web/pkg
```
