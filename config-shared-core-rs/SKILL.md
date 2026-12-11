---
name: config-shared-core-rs
stack: rust
description: Gerenciar o Shared Kernel Rust (Entity, ValueObject, DomainResult, UseCase). Usar quando o pedido envolver classes base transversais, DomainResult tipado ou traits de aplicação no workspace Cargo.
---

# Config Shared Core (Rust)

## Overview

Manter o crate `shared-kernel` com abstrações DDD reutilizáveis por todos os Bounded Contexts.

## Localização

- `crates/shared-kernel/src/`

## Estrutura

```
shared-kernel/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── entity.rs       # trait Entity { fn id(&self) -> &EntityId; }
    ├── value_object.rs # trait ValueObject
    ├── result.rs       # DomainResult<T> = std::result::Result<T, DomainErrors>
    ├── error.rs        # DomainError, DomainErrors, AppError
    └── use_case.rs     # trait UseCase<Input, Output>
```

## Workflow

1. Ler `references/rust-namespace-layout.md` — namespaces dos **módulos de BC** não repetem nomes de tipos.
2. Implementar ou estender tipos no kernel sem dependências de Axum/sqlx.
3. Publicar API estável via `lib.rs` (`pub use`).
4. Rodar `cargo test -p shared-kernel`.

## References

- `references/rust-namespace-layout.md` — layout modular obrigatório
- `references/shared-patterns-rs.md` — DomainResult, Entity, VO
- `../config-project-rs/assets/project-template-rs/crates/shared-kernel/` — template real do kernel copiado pelo bootstrap (`config-project-rs`)

## Global Standards

- Consultar `../skills-standards.md` seção **Rust Stack Standards**.
