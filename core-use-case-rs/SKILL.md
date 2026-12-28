---
name: core-use-case-rs
stack: rust
description: Criar use cases Rust implementando shared_kernel::UseCase. Usar quando o pedido envolver command handler, caso de uso ou orquestração application.
---

# Core Use Case (Rust)

## Overview

Use cases em `application/<verb>_<entity_snake>.rs` — struct `CreateCustomerUseCase` implementando `UseCase<CreateCustomerInDTO, CustomerOutDTO>`.

## Guidelines

- Injetar `Arc<dyn CustomerRepository>` (port, não adapter concreto).
- Orquestrar domínio; retornar `DomainResult`.
- Nome com sufixo `UseCase` (convenção da casa — ex.: `LoginUseCase`, `GetHealthDashboardUseCase`, `CreateCustomerUseCase`); siga o `AGENTS.md` do crate se houver convenção específica.
- DTOs de entrada/saída em `application/dto.rs` (`InDTO`/`OutDTO`, ver `core-dto-rs`).

## Workflow

1. Definir input/output DTOs.
2. Implementar struct + `UseCase` async.
3. Wire no handler Axum (`backend-controller-rs`).

## Global Standards

- Consultar `../config-shared-core-rs/references/rust-namespace-layout.md`.
