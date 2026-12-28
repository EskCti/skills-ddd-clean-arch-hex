# Dioxus — Padrão de CI/CD Mobile (Dioxus 0.7 / `dx`)

## CI (PR) — `.github/workflows/ci.yml`

```yaml
name: CI
on: [pull_request]
jobs:
  quality:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: clippy, rustfmt, llvm-tools-preview
      - run: cargo fmt --all -- --check
      - run: cargo clippy --workspace --all-targets -- -D warnings
      - run: cargo test --workspace
      - name: Mobile domain/application boundary check
        run: bash scripts/check-mobile-boundaries.sh
      - name: Coverage gate — mobile-dioxus domain+application ≥95%
        run: >-
          cargo llvm-cov -p mobile-dioxus --lib --summary-only --fail-under-lines 95
          --ignore-filename-regex '(infrastructure|presentation|services|navigation|widgets|shared|app\.rs|main\.rs)'
```

> O job de memory-check (nightly/LeakSanitizer ou valgrind) fica separado e é condicional a schedule/dispatch/labels — ver `config-cicd-rs`.

## Build nativo Android — `.github/workflows/mobile-native.yml`

- Gatilho apenas `workflow_dispatch` e `push` em tags `v*` (nunca em PR).
- Runner `ubuntu-latest` com `actions/setup-java@v4` (Java 17), `android-actions/setup-android@v3` e Rust targets Android.
- Instalar CLI pinado: `cargo install dioxus-cli --version 0.7.10 --locked`.
- Build sem assinatura: `(cd crates/mobile-dioxus && dx build --platform android --features mobile)`.

## Build nativo iOS (simulador) — `.github/workflows/mobile-native.yml`

- Runner `macos-latest` com Xcode/simulador e Rust targets `aarch64-apple-ios`, `aarch64-apple-ios-sim`, `x86_64-apple-ios`.
- Instalar CLI pinado: `cargo install dioxus-cli --version 0.7.10 --locked`.
- Build sem assinatura: `(cd crates/mobile-dioxus && dx build --platform ios --features mobile)`.

## Regras de segurança

- Keystores/certificados/provisioning profiles **nunca** no repo (`.gitignore` + GitHub Secrets).
- Builds nativos são opcionais (manual/tag) e não exigem segredos de assinatura em PRs.
- Secrets referenciados como `${{ secrets.* }}` apenas em workflows de release.
- `DUX_API_BASE_URL` é compile-time (`option_env!`); injete no step de build nativo se necessário.
