---
name: test-dioxus-unit-rs
stack: rust
description: Testes unitários de domínio/aplicação e render tests de componentes Dioxus 0.7 (dioxus-ssr + VirtualDom), com cobertura ≥95% em domain+application. Usar quando o pedido envolver testes unitários Rust mobile, render tests Dioxus, ou gate de cobertura do app.
---

# Test Dioxus — Unit

## Overview

Testes do app Dioxus 0.7: domínio/aplicação (≥95% lines, conforme `skills-standards.md` §Test Coverage) + render tests de telas/widgets/guards com **`dioxus-ssr` + `VirtualDom`** (sem `dioxus-testing`/device).

## Config

- Domínio/aplicação: `#[cfg(test)] mod tests` no mesmo arquivo (padrão `test-unit-rs`), com fakes/mocks de ports; sem runtime Dioxus.
- Render tests: `tests/render_screens.rs` (arquivo de integração) com `dioxus-ssr = "0.7"` em dev-dependencies:
  - componentes apresentacionais com props: `dioxus_ssr::render_element(rsx! { ... })`;
  - componentes com hooks/contexto: `VirtualDom::new(...)` + `vdom.rebuild_in_place()` + `dioxus_ssr::render(&vdom)`;
  - guards/rotas: combinar `dioxus-history`/`dioxus-router` (ex.: `Router`/`MemoryHistory`) ou testar decisão pura + render.
- Separe container (hook/use case/signals) de componente apresentacional com props para permitir render test.
- `cargo test -p mobile-dioxus` roda no host com features padrão (`default = []`, sem GTK/WebKit/Android/iOS).
- Cobertura: `cargo llvm-cov -p mobile-dioxus --lib --summary-only --fail-under-lines 95 --ignore-filename-regex '(infrastructure|presentation|services|navigation|widgets|shared|app\.rs|main\.rs)'` — mede só `domain`+`application`; render tests em `tests/` ficam fora do gate.

## Exemplo (render test com `dioxus-ssr`)

```rust
use dioxus::prelude::*;

#[test]
fn error_list_renders_all_errors_in_order() {
    let errors = vec!["primeiro".to_string(), "segundo".to_string()];
    let html = dioxus_ssr::render_element(rsx! {
        ErrorList { errors: errors.clone() }
    });
    for e in errors {
        assert!(html.contains(&e));
    }
}
```

## Checklist

- VO: válido + cada regra inválida (acumulando múltiplos erros).
- Entity: factory feliz + cada invariante.
- Use case: feliz, precondições, falha de dependência, efeitos colaterais.
- Screen: loading, sucesso, vazio, erro com **lista** completa (ordem recebida).
- Guard: decisão pura (`private_route_decision`/`public_only_route_decision`) + render/redirect.
- Widget: props default e render.

## Global Standards

- Consultar `../skills-standards.md` §Test Coverage.
