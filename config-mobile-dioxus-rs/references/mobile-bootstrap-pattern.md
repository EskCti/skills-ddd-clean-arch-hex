# Dioxus Mobile — Padrão de Bootstrap (Dioxus 0.7 / `dx`)

## Pré-requisitos

- Workspace Cargo existente (`config-project-rs`).
- Host/CI Linux: apenas `rustup` estável (features padrão do crate não puxam GTK/WebKit).
- Builds nativos (opcionais, manual/tag):
  - Rust targets Android: `rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android`
  - CLI `dx` 0.7.x: `cargo install dioxus-cli --version 0.7.10 --locked` (ou binário `dx-x86_64-unknown-linux-gnu`)
  - Android: Java 17, Android SDK + NDK (`ANDROID_HOME`, `ANDROID_NDK_HOME`); iOS: macOS + Xcode/simulador.

> **Não** usar `cargo-mobile`, Dioxus 0.6 nem pastas `android/`/`ios/` geradas no repo. O `dx` gera os artefatos de bundle em `target/dx` (fora do versionamento).

## Cargo.toml (crate `mobile-dioxus`)

```toml
[package]
name = "mobile-dioxus"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["lib", "cdylib", "staticlib"]

[[bin]]
name = "mobile-dioxus"
path = "src/main.rs"

[features]
default = []
desktop = ["dioxus/desktop", "dioxus/launch"]
mobile = ["dioxus/mobile", "dioxus/launch"]

[dependencies]
dioxus = { version = "0.7", default-features = false, features = ["lib"] }
dioxus-router = "0.7"
serde = { workspace = true }
serde_json = { workspace = true }
shared-kernel = { workspace = true }
async-trait = { workspace = true }
reqwest = { version = "0.12", default-features = false, features = ["json", "rustls-tls"] }
tokio = { workspace = true }
chrono = { workspace = true }
thiserror = { workspace = true }
rand = { workspace = true }

[dev-dependencies]
dioxus-ssr = "0.7"
axum = { workspace = true }
http-body-util = { workspace = true }
tower = { workspace = true }
tokio = { workspace = true }
```

> **Workspace**: adicionar `"crates/mobile-dioxus"` em `[workspace].members` no `Cargo.toml` raiz e commitar `Cargo.lock`.
> **Features**: `default = []` permite `cargo check/clippy/test -p mobile-dioxus` no host sem renderer; `desktop`/`mobile` habilitam o renderer WebView + `dioxus/launch`. Em Dioxus 0.7, `mobile` depende de `dioxus-desktop`, não de `dioxus/native`.

## Dioxus.toml

```toml
[application]
name = "portfolio-mobile"
default_platform = "mobile"

[web.app]
title = "Portfolio Hub Mobile"

[web.resource]
style = ["assets/style.css"]
```

## Entrypoints

`main.rs` só chama `launch` sob feature de renderer; no host há fallback para compilar o binário:

```rust
#[cfg(any(feature = "desktop", feature = "mobile"))]
fn main() {
    dioxus::launch(mobile_dioxus::app::App);
}

#[cfg(not(any(feature = "desktop", feature = "mobile")))]
fn main() {
    eprintln!("mobile-dioxus sem renderer: use --features desktop ou --features mobile");
}
```

`lib.rs` expõe os módulos públicos:

```rust
pub mod app;
pub mod features;
pub mod navigation;
pub mod services;
pub mod shared;
pub mod widgets;
```

## Configuração

- `DUX_API_BASE_URL` é lida em **compile-time** (`option_env!`) com fallback `http://localhost:4000`; emulador Android usa `http://10.0.2.2:4000`. Documentar no `.env.example` e exportar antes do build (`dx serve`/`dx build`).
- Cliente HTTP tipado em `services/api_client.rs` (base URL injetável, `TokenProvider`, `SessionInvalidatorPort`, retry GET 5xx/timeout, `204`, `{ "errors": [...] }`).
- Estilo: CSS estático em `assets/style.css` (exceção documentada ao Tailwind do web).

## Validação

```bash
# Host (sem toolchain móvel)
cargo check -p mobile-dioxus
cargo clippy -p mobile-dioxus --all-targets -- -D warnings
cargo test -p mobile-dioxus

# Nativo (local/CI manual-tag)
(cd crates/mobile-dioxus && dx build --platform android --features mobile)
(cd crates/mobile-dioxus && dx build --platform ios --features mobile)
```
