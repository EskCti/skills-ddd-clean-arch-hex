---
name: core-value-object-rs
stack: rust
description: Criar Value Objects Rust imutáveis com validação e shared_kernel::DomainResult. Usar quando o pedido envolver VO, validação de domínio ou struct com invariantes em Rust.
---

# Core Value Object (Rust)

## Overview

VOs em `modules::<bc>::domain::value_objects` — `domain/value_objects.rs` (flat, padrão do Portfolio Hub) ou `domain/value_objects/<name>.rs`; o tipo é exportado como `domain::Email`, **não** `value_objects::email::Email` aninhado.

## Guidelines

- Ler `references/value-object-pattern-rs.md` e `../config-shared-core-rs/references/rust-namespace-layout.md`.
- Struct ou newtype com validação em `try_new` / `new` → `DomainResult<Self>` acumulando `DomainErrors`.
- Implementar `shared_kernel::ValueObject`.
- Siga o `AGENTS.md` do crate para o layout (arquivo único `value_objects.rs` ou arquivo por VO).

## Workflow

1. Identificar regras e normalização.
2. Criar/editar em `domain/value_objects.rs` ou `domain/value_objects/<name>.rs`.
3. Re-exportar em `domain/mod.rs`/`domain/value_objects/mod.rs` conforme o layout (`pub use ...::Email`).
4. Testes em `#[cfg(test)]` ou `tests/` do crate — skill `test-unit-rs`.

## Global Standards

- Consultar `../skills-standards.md` seção Rust.
