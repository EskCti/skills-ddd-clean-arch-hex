---
name: config-dioxus-cicd-rs
stack: rust
description: CI/CD para app mobile Dioxus 0.7 com Dioxus CLI (dx) — gate de qualidade/cobertura/fronteiras no PR e builds nativos Android/iOS opcionais (manual/tag) sem segredos de assinatura. Usar quando o pedido envolver pipeline mobile, GitHub Actions para app, build Android/iOS com dx ou preparação de release.
---

# Config Dioxus — CI/CD

## Overview

Pipeline do app mobile Dioxus 0.7 (`crates/mobile-dioxus`): qualidade no PR (fmt, clippy, testes, cobertura ≥95% domain+application, fronteiras e memory-check) e builds nativos Android/iOS opcionais via `dx` em workflow manual/tag, sem keystores/certificados no PR. Complementa o pipeline base de `config-cicd-rs`.

## Config

- **CI (PR)**: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, gate de cobertura mobile domain+application ≥95% e `scripts/check-mobile-boundaries.sh`.
- **Cobertura mobile**: `cargo llvm-cov -p mobile-dioxus --lib --summary-only --fail-under-lines 95 --ignore-filename-regex '(infrastructure|presentation|services|navigation|widgets|shared|app\.rs|main\.rs)'` (mede apenas `domain`+`application`).
- **Memory-check (Rust)**: `scripts/check-memory-rs.sh` com `MEMORY_CHECK_PACKAGE=mobile-dioxus` (LeakSanitizer nightly ou fallback valgrind).
- **Build Android (nativo, opcional)**: `dx build --platform android --features mobile` em Ubuntu com Java 17, Android SDK/NDK e Rust targets Android (`aarch64-linux-android`, `armv7-linux-androideabi`, `i686-linux-android`, `x86_64-linux-android`).
- **Build iOS (nativo, opcional)**: `dx build --platform ios --features mobile` em `macos-latest` com Xcode/simulador e targets iOS.
- **Workflow nativo**: `mobile-native.yml` apenas `workflow_dispatch` e tags `v*`, com `dioxus-cli` pinado em `0.7.10`; sem assinatura/publicação em PR.
- **Assinatura/publicação (evolução futura)**: keystores/certificados/provisioning profiles apenas em GitHub Secrets; releases assinados em workflows separados por tag.

## Regras

- **Nunca** commitar keystores, certificados ou provisioning profiles (`.gitignore`).
- PRs rodam apenas lint/test/coverage/fronteiras/memory-check; build nativo não dispara em PR.
- `dx` pinado na mesma série do Dioxus do crate (`0.7.10`); `DUX_API_BASE_URL` é compile-time (`option_env!`) e pode ser injetada no step de build nativo.
- Features padrão do crate (`default = []`) no CI Linux; `desktop`/`mobile` só nos builds nativos.

## References

- Consultar `references/cicd-dioxus-pattern.md` para workflows YAML.
- Consultar `../config-cicd-rs/SKILL.md` para o pipeline base (clippy/test/coverage/memory-check).

## Global Standards

- Consultar `../skills-standards.md` §Test Coverage e §Epic DoD.
