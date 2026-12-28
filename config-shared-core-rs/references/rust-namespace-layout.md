# Rust — Layout modular e namespaces (Clean Architecture)

Referência obrigatória para **todos** os skills `-rs` de backend.

## Princípio: camadas sim, redundância não

Organize por **Bounded Context** (módulo) e **camada arquitetural**. O tipo principal vive na camada — **não** repita o nome do agregado como submódulo.

| Evitar (redundante) | Usar (profissional) |
|---------------------|---------------------|
| `customers::domain::customer::Customer` | `customers::domain::Customer` |
| `domain::cliente::Cliente` | `customers::domain::Customer` |
| `customers::Customer::Customer` | `customers::domain::Customer` |
| `infrastructure::customer_repository::CustomerRepository` (port) | `customers::domain::ports::CustomerRepository` (trait) |
| `CustomerEntity` no domínio | `Customer` no domínio; `CustomerRecord` na infra |

**Código em inglês** (`Customer`, `Email`). Português só em docs, UI e comentários de negócio quando necessário.

## Árvore padrão por Bounded Context

Cada BC é um módulo em `crates/api/src/modules/<bc>/` (kebab-case na pasta, snake_case no `mod`). Arquivos podem ser **flat por camada** (padrão do Portfolio Hub: `entities.rs`/`<aggregate>.rs`, `value_objects.rs`, `ports.rs`) ou subpastas por tipo — o que importa é o path lógico sem submódulo redundante e seguir o `AGENTS.md` do crate:

```
modules/customers/
├── mod.rs                 # re-export público do BC
├── domain/
│   ├── mod.rs             # pub use ...; pub mod ports; pub mod value_objects;
│   ├── entity.rs          # struct Customer (ou <aggregate>.rs / entities.rs)
│   ├── services.rs        # domain services (Policy, Calculator) — core-domain-service-rs
│   ├── ports.rs           # traits (ex.: CustomerRepository) — ou ports/repository.rs
│   └── value_objects.rs   # structs Email, Cpf — ou value_objects/<vo>.rs
├── application/
│   ├── mod.rs
│   ├── dto.rs             # CreateCustomerInDTO, CustomerOutDTO (ou *Params p/ query)
│   ├── create_customer.rs # CreateCustomerUseCase (handler / use case)
│   └── get_customer.rs    # GetCustomerByIdUseCase (query)
├── infrastructure/
│   ├── mod.rs
│   └── persistence/       # ou flat (ex.: sqlx_customer_repository.rs)
│       ├── mod.rs
│       └── repository_sqlx.rs  # struct CustomerSqlxRepository implements CustomerRepository
└── interfaces/
    ├── mod.rs
    └── http/
        ├── mod.rs         # router do BC (ou routes.rs)
        └── handlers.rs    # handlers thin
```

## Paths Rust resultantes

```rust
// Domínio
crate::modules::customers::domain::Customer
crate::modules::customers::domain::Email
crate::modules::customers::domain::ports::CustomerRepository

// Aplicação
crate::modules::customers::application::CreateCustomerUseCase
crate::modules::customers::application::CustomerOutDTO

// Infra (adapter com nome distinto do port)
crate::modules::customers::infrastructure::persistence::CustomerSqlxRepository

// HTTP (Axum)
crate::modules::customers::interfaces::http::create_customer
```

## Regras de arquivos

| Regra | Detalhe |
|-------|---------|
| Path lógico flat por camada | `domain::Customer`, `domain::Email`, `domain::ports::CustomerRepository` |
| Arquivos por camada | `domain/entities.rs` ou `<aggregate>.rs`; `domain/value_objects.rs` ou `value_objects/<vo>.rs`; `domain/ports.rs` ou `ports/<...>.rs` (siga o `AGENTS.md` do crate) |
| Pasta BC | kebab-case: `modules/customers/` |
| Módulo Rust | snake_case: `mod customers;` |
| Port (trait) | sempre em `domain::ports`, adapter com nome distinto (`*SqlxRepository`/`*RepositorySqlx`) |
| Record de persistência | `CustomerRecord` ou `customer_row` — **nunca** `Customer` na infra |
| DTO | sufixo `InDTO` / `OutDTO` (ou `*Params` para query) na camada `application`; siga o `AGENTS.md` do crate |
| Use case/query | sufixo `UseCase` (`LoginUseCase`, `GetHealthDashboardUseCase`, `CreateCustomerUseCase`); siga o `AGENTS.md` do crate |
| Handlers HTTP | funções em `interfaces::http::handlers`, thin — delegam ao use case; rotas em `interfaces/http/mod.rs` (ou `routes.rs`) |

## Workspace Cargo (bootstrap)

```
project-root/
├── Cargo.toml              # [workspace]
├── crates/
│   ├── shared-kernel/      # Entity, ValueObject, Result, UseCase trait
│   └── api/                # Axum binary + modules/*
├── migrations/             # sqlx migrate (config-sqlx-rs)
├── tests/
│   └── integration/        # test-e2e-rs
├── docker-compose.yml
└── .env.example
```

## `mod.rs` do BC (exemplo)

```rust
//! Bounded context: customers

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;

pub use domain::Customer;
```

## `domain/mod.rs` (exemplo)

```rust
mod entity;

pub mod ports;
pub mod value_objects;

pub use entity::Customer;
```

## Anti-patterns

- Módulo aninhado com mesmo nome do tipo (`customer/customer.rs` exportando `Customer` dentro de `mod customer`).
- Misturar port e adapter no mesmo arquivo.
- Importar `sqlx` ou `axum` dentro de `domain/` ou `application/`.
- BC gigante sem subpastas por camada.
