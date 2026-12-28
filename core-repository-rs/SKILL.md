---
name: core-repository-rs
stack: rust
description: Criar ports (traits) de repositório em domain/ports Rust. Usar quando o pedido envolver trait Repository, port de persistência ou contrato async de domínio.
---

# Core Repository (Rust)

## Overview

Traits em `domain/ports` — `domain/ports.rs` (flat, padrão do Portfolio Hub) ou `domain/ports/<...>.rs`; ex.: `CustomerRepository` em `modules::customers::domain::ports::CustomerRepository`.

## Guidelines

- Trait no **domínio**; implementação sqlx fica em `infrastructure` (ex.: `CustomerSqlxRepository`/`CustomerRepositorySqlx`).
- Métodos async com `#[async_trait]` retornando `shared_kernel::DomainResult`.
- Nome do trait: `<Entity>Repository` (sem prefixo `I`).
- Siga o `AGENTS.md` do crate para o layout (flat `ports.rs` ou subpasta `ports/`).

## Workflow

1. Definir operações do aggregate.
2. Criar trait em `domain/ports.rs` ou `domain/ports/<...>.rs`.
3. Re-exportar em `domain::ports` (e `domain/mod.rs` quando flat).
4. Adapter via `backend-data-rs`.

## Global Standards

- Consultar `../config-shared-core-rs/references/rust-namespace-layout.md`.
