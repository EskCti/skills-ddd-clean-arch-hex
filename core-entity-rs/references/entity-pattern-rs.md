# Entity — Rust

Path: `modules/<bc>/domain/<entity>.rs` ou `domain/entities.rs` (flat por BC; siga o `AGENTS.md` do crate)

Failures: `Err(DomainErrors)` — sempre a lista completa. Combine VOs antes de construir a entidade.

```rust
use shared_kernel::{combine2, DomainResult, Entity, EntityId};

use super::value_objects::{Email, CustomerName};

pub struct Customer {
    id: EntityId,
    name: CustomerName,
    email: Email,
}

impl Customer {
    pub fn try_new(id: EntityId, raw_name: &str, raw_email: &str) -> DomainResult<Self> {
        let (name, email) = combine2(
            CustomerName::try_new(raw_name),
            Email::try_new(raw_email),
        )?;
        Ok(Self { id, name, email })
    }
}
```

Import: `crate::modules::customers::domain::Customer`
