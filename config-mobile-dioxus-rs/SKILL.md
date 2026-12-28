---
name: config-mobile-dioxus-rs
stack: rust
description: Inicializar ou continuar app mobile Dioxus 0.7 (iOS/Android via WebView, desktop para dev) em workspace Cargo junto ao backend Axum (crates/mobile-dioxus). Usar quando o pedido envolver bootstrap Dioxus mobile, Dioxus CLI (dx), setup de plataforma mobile Rust, ou padronização full-stack Axum + Dioxus.
---

# Config Mobile — Dioxus (Rust)

## Overview

Bootstrap do app **Dioxus 0.7** no mesmo workspace Cargo do backend Axum (`config-project-rs`). Clean Architecture por feature: `domain` / `application` / `infrastructure` / `presentation` — camadas de domínio e aplicação **sem** dependências Dioxus/reqwest.

> **Padrão**: reutiliza `shared_kernel::DomainResult`/`DomainErrors` e espelha os DTOs do contrato HTTP da API em `application/dto.rs` (o cliente HTTP vive em `infrastructure`; não importa o crate `api`). Ver `config-fullstack-rust-rs`.

> **Versões**: Dioxus `0.7.x` (validado em `0.7.10`) com `dioxus` `default-features = false` + feature `lib`, `dioxus-router` `0.7` e `dioxus-ssr` `0.7` (dev). CLI `dx` da mesma série (`cargo install dioxus-cli --version 0.7.10 --locked` ou release binário). **Não** usar Dioxus 0.6/`cargo-mobile`/pastas `android/` e `ios/` geradas.

## Estrutura alvo

```
project-root/
├── Cargo.toml                    # workspace: shared-kernel, api, web-leptos, mobile-dioxus
├── crates/
│   ├── shared-kernel/
│   ├── api/                      # Axum API (:4000)
│   └── mobile-dioxus/            # App Dioxus (iOS/Android via WebView; desktop dev)
│       ├── Cargo.toml            # features: default = [], desktop, mobile
│       ├── Dioxus.toml
│       ├── src/
│       │   ├── lib.rs
│       │   ├── main.rs           # dioxus::launch só sob desktop/mobile; fallback no host
│       │   ├── app.rs            # App raiz + Router + providers
│       │   ├── features/         # um subdir por BC
│       │   │   └── <bc>/
│       │   │       ├── domain/         # entidades/VOs/ports — sem Dioxus/reqwest
│       │   │       ├── application/    # use cases + DTOs — sem Dioxus/reqwest
│       │   │       ├── infrastructure/ # gateways HTTP (reqwest)
│       │   │       └── presentation/   # screens/widgets
│       │   ├── widgets/          # componentes reutilizáveis
│       │   ├── services/         # api_client, registry (composition root)
│       │   ├── navigation/       # rotas tipadas + guards + shell
│       │   └── shared/           # auth store, helpers de erro
│       ├── assets/style.css      # CSS estático (exceção ao Tailwind do web)
│       └── tests/                # render tests (dioxus-ssr) + E2E de contrato (stub Axum)
└── .env.example                  # DUX_API_BASE_URL
```

## Namespaces (obrigatório)

Consultar `references/dioxus-namespace-layout.md`:

- ✅ `features::customers::domain::Customer`
- ✅ `features::customers::presentation::CustomerListScreen`
- ❌ `features::customers::domain::customer::Customer`
- ❌ lógica de negócio em `#[component]` (usar use cases)

## Workflow

1. Garantir que `config-project-rs` já rodou (`Cargo.toml` workspace na raiz).
2. Criar o crate `crates/mobile-dioxus` seguindo `references/mobile-bootstrap-pattern.md` (`crate-type = ["lib", "cdylib", "staticlib"]`, features `default = []`/`desktop`/`mobile`, `Dioxus.toml`, `assets/style.css`, entrypoints). Se preferir, peça ao agent **`Config Mobile Dioxus (Rust)`** para gerar o scaffold.
3. Adicionar `"crates/mobile-dioxus"` ao `[workspace].members`.
4. Instalar targets Rust Android para builds nativos (opcionais no host/CI):
   ```bash
   rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
   cargo install dioxus-cli --version 0.7.10 --locked   # ou binário dx 0.7.10
   ```
5. Configurar `.env`: `DUX_API_BASE_URL` (compile-time via `option_env!`, fallback `http://localhost:4000`; emulador Android `http://10.0.2.2:4000`; ver `config-fullstack-rust-rs`).
6. **Recomendado**: executar `core-dioxus-state-rs` (sessão/stores), `core-dioxus-navigation-rs` (rotas/guards) e `backend-dioxus-api-client-rs` (cliente tipado/retry/RN-008) para o shell base.
7. Validar no host (sem toolchain móvel):
   ```bash
   cargo check -p mobile-dioxus
   cargo clippy -p mobile-dioxus --all-targets -- -D warnings
   cargo test -p mobile-dioxus
   bash scripts/check-mobile-boundaries.sh
   ```
8. Builds nativos (workflow manual/tag ou local com SDK/NDK/emulador):
   ```bash
   cd crates/mobile-dioxus
   dx build --platform android --features mobile
   dx build --platform ios --features mobile
   # dev com emulador aberto:
   DUX_API_BASE_URL=http://10.0.2.2:4000 dx serve --platform android --features mobile
   ```

## Integração com API Axum

- Gateways HTTP em `infrastructure/` usam `reqwest` (json + rustls) apontando para `DUX_API_BASE_URL` (compile-time `option_env!` com fallback `DEFAULT_BASE_URL`), injetando `Bearer` via porta `TokenProvider` apenas em rotas autenticadas.
- `domain`/`application` não importam `dioxus`, `reqwest` nem APIs de plataforma.
- CORS no crate `api`: liberar origem de dev do web/desktop se necessário (mobile nativo não sofre CORS).
- Em produção: URL pública injetada em tempo de build/env.

## Commands

```bash
# Host (CI Linux, sem toolchain móvel)
cargo test -p mobile-dioxus
cargo llvm-cov -p mobile-dioxus --lib --summary-only --fail-under-lines 95 \
  --ignore-filename-regex '(infrastructure|presentation|services|navigation|widgets|shared|app\.rs|main\.rs)'
bash scripts/check-mobile-boundaries.sh

# Nativo (manual/tag; ver config-dioxus-cicd-rs)
(cd crates/mobile-dioxus && dx build --platform android --features mobile)
(cd crates/mobile-dioxus && dx build --platform ios --features mobile)
```

## References

- Consultar `references/dioxus-namespace-layout.md` para layout de camadas.
- Consultar `references/mobile-bootstrap-pattern.md` para detalhes de bootstrap/features.
- Consultar `../config-project-rs/SKILL.md` para backend Axum.
- Consultar `../config-fullstack-rust-rs/SKILL.md` para integração full-stack (Axum + Leptos + Dioxus).
- Consultar `../skills-standards.md` para convenções globais.

## Global Standards

- Consultar `../skills-standards.md` para padrões globais de nomenclatura e convenções gerais entre skills.
