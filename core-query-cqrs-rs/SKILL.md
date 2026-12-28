---
name: core-query-cqrs-rs
stack: rust
description: Criar queries CQRS Rust (leitura) na camada application. Usar quando o pedido envolver busca por id, listagem ou projeção read-only.
---

# Core Query CQRS (Rust)

## Overview

Queries em `application/get_<entity>_by_id.rs` ou `application/list_<bc>.rs` — struct `<Verb><Entity>UseCase` implementando `UseCase<QueryInput, Output>` (não existe trait `Query` dedicado: queries e commands usam o mesmo `shared_kernel::UseCase`).

## Exemplo mínimo (query read-only)

```rust
use shared_kernel::{DomainResult, UseCase};

use crate::modules::customers::application::CustomerOutDTO;
use crate::modules::customers::domain::ports::CustomerRepository;

pub struct GetCustomerByIdUseCase {
    pub repository: Arc<dyn CustomerRepository>,
}

impl UseCase<Uuid, Option<CustomerOutDTO>> for GetCustomerByIdUseCase {
    async fn execute(&self, id: Uuid) -> DomainResult<Option<CustomerOutDTO>> {
        match self.repository.find_by_id(id).await? {
            None => Ok(None),
            Some(customer) => Ok(Some(CustomerOutDTO::from(&customer))),
        }
    }
}
```

## Guidelines

- Read-only; sem mutar aggregate.
- Pode retornar DTO diretamente (`CustomerOutDTO::from` — ver `core-dto-rs`).
- Mesmas regras de namespace e sufixo `UseCase` que use cases (`modules::<bc>::application::<Name>`); siga o `AGENTS.md` do crate se houver convenção específica.

## Global Standards

- Consultar `../skills-standards.md` seção Rust.
