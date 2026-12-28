# Full-Stack Rust — Padrão de Integração (Axum + Leptos + Dioxus)

## Workspace

```toml
[workspace]
members = ["crates/shared-kernel", "crates/api", "crates/web-leptos", "crates/mobile-dioxus"]
resolver = "2"
```

## Contrato de erros compartilhado

- `shared_kernel::DomainResult<T>` com `Err(DomainErrors)` em backend, web e mobile.
- API responde `{ "errors": [...] }` (lista completa, RN-008) — clientes (Leptos/Dioxus) preservam a lista.

## Clientes HTTP

1. Fonte de verdade: `crates/api/src/modules/<bc>/interfaces/http/mod.rs` + `handlers.rs` (ou `routes.rs` quando o BC separar).
2. Para cada rota, implementar:
   - Leptos: `features/<bc>/infrastructure/` (reqwest, DTO serde espelhado).
   - Dioxus: `services/api_client.rs` + `features/<bc>/infrastructure/` (reqwest + retry, `DUX_API_BASE_URL`).
3. DTOs **espelhados** (serde) em `features/<bc>/application/dto.rs` de cada cliente (não importar o crate `api`); compartilhar apenas `shared-kernel`.
4. Base URL injetável: `API_BASE_URL` (Leptos) e `DUX_API_BASE_URL` (Dioxus, compile-time via `option_env!` com fallback).

## CORS e envs

```bash
# api/.env
CORS_ORIGINS=http://localhost:3000
# web-leptos/.env
API_BASE_URL=http://localhost:4000
# mobile-dioxus (export no build; option_env!)
DUX_API_BASE_URL=http://10.0.2.2:4000   # emulador Android; localhost no desktop
```

## Produção

- Reverse proxy: `/api` → api (:4000), `/` → web-leptos (:3000).
- Mobile aponta para URL pública da API no build (`DUX_API_BASE_URL`).
- Docker: `config-docker-rs` (api) + build estático/SSR do web; `config-dioxus-cicd-rs` para mobile (dx 0.7.x).

## Validação final

```bash
cargo check --workspace
cargo test --workspace
cargo llvm-cov -p api --lib --summary-only --fail-under-lines 95 \
  --ignore-filename-regex '(identity|catalog|showcase|gateway|bulk|flags|pdf)/(infrastructure|interfaces)'
cargo llvm-cov -p mobile-dioxus --lib --summary-only --fail-under-lines 95 \
  --ignore-filename-regex '(infrastructure|presentation|services|navigation|widgets|shared|app\.rs|main\.rs)'
bash scripts/check-mobile-boundaries.sh
```
