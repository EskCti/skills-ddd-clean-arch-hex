---
name: core-entity-rs
stack: rust
description: Criar entidades de domínio Rust (aggregate roots) com Entity, DomainResult e VOs. Usar quando o pedido envolver entity, aggregate ou regras de negócio em modules/<bc>/domain.
---

# Core Entity (Rust)

## Overview

Entidade em `domain/<entity>.rs` ou `domain/entities.rs` (flat por BC) — path lógico `modules::customers::domain::Customer`. Nunca `domain::customer::Customer`.

## Guidelines

- Ler `references/entity-pattern-rs.md` e `../config-shared-core-rs/references/rust-namespace-layout.md`.
- Implementar `shared_kernel::Entity`.
- Factory `try_new` retornando `DomainResult<Self>` com `Err(DomainErrors)`; combinar erros de todos os VOs.
- Comportamento via métodos de domínio (`deactivate`, etc.).
- **Proibido** `domain/customer/mod.rs` com `struct Customer` dentro de `mod customer`.
- Siga o `AGENTS.md` do crate para o layout de arquivos (flat `entities.rs` ou `<aggregate>.rs`).

## Workflow

1. Mapear VOs e invariantes.
2. Implementar em `domain/<entity>.rs` ou `domain/entities.rs`.
3. Re-exportar em `domain/mod.rs` (`pub use ...::Customer`).
4. Testes unitários — `test-unit-rs`.

## Global Standards

- Consultar `../skills-standards.md` seção Rust.
