# Leptos Entity Pattern (Rust puro + shared_kernel::DomainResult)

## Entidade — features/customers/domain/entity.rs

```rust
use shared_kernel::{DomainError, DomainErrors, DomainResult};

#[derive(Clone, Debug, PartialEq)]
pub struct Customer {
    id: String,
    name: String,
    email: String,
    cpf: String,
    is_active: bool,
}

impl Customer {
    pub fn try_new(id: String, name: String, email: String, cpf: String) -> DomainResult<Self> {
        let mut errors = DomainErrors::new();

        let name = name.trim().to_string();
        if name.len() < 2 {
            errors.add(DomainError::validation("Nome deve ter pelo menos 2 caracteres"));
        }

        let email = email.trim().to_lowercase();
        if !email.contains('@') || !email.contains('.') {
            errors.add(DomainError::validation("Email inválido"));
        }

        let cpf: String = cpf.chars().filter(|c| c.is_ascii_digit()).collect();
        if cpf.len() != 11 {
            errors.add(DomainError::validation("CPF deve ter 11 dígitos"));
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        Ok(Self {
            id,
            name,
            email,
            cpf,
            is_active: true,
        })
    }

    pub fn id(&self) -> &str { &self.id }
    pub fn name(&self) -> &str { &self.name }
    pub fn email(&self) -> &str { &self.email }
    pub fn cpf(&self) -> &str { &self.cpf }
    pub fn is_active(&self) -> bool { self.is_active }

    pub fn deactivate(self) -> Self {
        Self { is_active: false, ..self }
    }
}
```

## Ports — domain/ports.rs

```rust
use super::entity::Customer;
use shared_kernel::DomainResult;

#[async_trait::async_trait]
pub trait CustomerRepository: Send + Sync {
    async fn find_all(&self) -> DomainResult<Vec<Customer>>;
    async fn find_by_id(&self, id: &str) -> DomainResult<Customer>;
    async fn find_by_email(&self, email: &str) -> DomainResult<Option<Customer>>;
    async fn create(&self, customer: &Customer) -> DomainResult<Customer>;
}
```

## Checklist

- [ ] Entidade em `domain/entity.rs` — sem `leptos`, `reqwest`, `serde`
- [ ] `try_new()` acumula erros → `Err(DomainErrors)` (lista completa)
- [ ] Getters para campos (sem expor struct mutável)
- [ ] Trait repository em `domain/ports.rs`
