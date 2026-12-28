# Value Object — Rust

Path: `crates/api/src/modules/customers/domain/value_objects.rs` ou `domain/value_objects/email.rs` (siga o `AGENTS.md` do crate)

```rust
use shared_kernel::{DomainError, DomainErrors, DomainResult, ValueObject};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl ValueObject for Email {}

impl Email {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim().to_lowercase();
        let mut errors = DomainErrors::new();
        if trimmed.is_empty() {
            errors.add(DomainError::new("email must not be blank"));
        }
        if !trimmed.contains('@') {
            errors.add(DomainError::new("invalid email format"));
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Self(trimmed))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
```

`domain/mod.rs` re-exporta: `pub use value_objects::Email;` → path lógico `domain::Email`.
