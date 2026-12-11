# Leptos UseCase Pattern (Rust puro + async DomainResult)

## CreateCustomer — application/create_customer.rs

```rust
use std::sync::Arc;

use shared_kernel::{DomainError, DomainResult};

use crate::features::customers::domain::entity::Customer;
use crate::features::customers::domain::ports::CustomerRepository;

pub struct CreateCustomerInput {
    pub name: String,
    pub email: String,
    pub cpf: String,
}

pub struct CreateCustomer {
    repository: Arc<dyn CustomerRepository>,
}

impl CreateCustomer {
    pub fn new(repository: Arc<dyn CustomerRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, input: CreateCustomerInput) -> DomainResult<Customer> {
        let entity = match Customer::try_new(
            uuid::Uuid::new_v4().to_string(),
            input.name,
            input.email,
            input.cpf,
        ) {
            Ok(entity) => entity,
            Err(errors) => return Err(errors),
        };
        // Regra: email único
        match self.repository.find_by_email(entity.email()).await {
            Ok(Some(_)) => {
                return Err(DomainError::validation("Email já cadastrado").into());
            }
            Ok(None) => {}
            Err(errors) => return Err(errors),
        }
        self.repository.create(&entity).await
    }
}

pub struct ListCustomers {
    repository: Arc<dyn CustomerRepository>,
}

impl ListCustomers {
    pub fn new(repository: Arc<dyn CustomerRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(&self) -> DomainResult<Vec<Customer>> {
        self.repository.find_all().await
    }
}
```

## Checklist

- [ ] Use cases são structs Rust simples (sem `leptos::*`)
- [ ] `execute()` é `async` e retorna `DomainResult<T>`
- [ ] Validações de domínio delegadas à entidade (`try_new`)
- [ ] Regras de negócio no use case (email único, etc.)
- [ ] Repository injetado via `Arc<dyn Trait>`
