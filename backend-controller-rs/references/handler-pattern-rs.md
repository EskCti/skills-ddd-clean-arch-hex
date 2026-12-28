# Handler HTTP Axum — Rust

Path: `crates/api/src/modules/customers/interfaces/http/handlers.rs`

## Regra central

Handler **fino**: extrai `State<AppState>`, resolve o use case (com o port `Arc<dyn ...>` já injetado no `AppState` no composition root) e mapeia `DomainResult<_>` → HTTP tipado. **Sem** validar VOs, **sem** sqlx, **sem** regras de negócio.

## AppState (composition root)

`AppState` expõe os ports construídos na infraestrutura (ver `backend-data-rs`). O handler **não** recebe `PgPool` nem instancia repositório:

```rust
use std::sync::Arc;

use crate::modules::customers::domain::ports::CustomerRepository;

#[derive(Clone)]
pub struct AppState {
    pub repository: Arc<dyn CustomerRepository>,
}
```

## Resposta de erro tipada

Evite `Json<serde_json::Value>`: use um struct serializável e `StatusCode`.

```rust
use axum::http::StatusCode;
use axum::Json;
use serde::Serialize;
use shared_kernel::DomainErrors;

#[derive(Serialize)]
pub struct ErrorResponse {
    pub errors: Vec<String>,
}

fn error_response(status: StatusCode, errors: &DomainErrors) -> (StatusCode, Json<ErrorResponse>) {
    let messages = errors.iter().map(|e| e.message().to_string()).collect();
    (status, Json(ErrorResponse { errors: messages }))
}
```

## Create — 201 / 400 com lista completa (§5.1)

```rust
use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde::Serialize;

use crate::AppState;
use crate::modules::customers::application::{CreateCustomerInDTO, CreateCustomerUseCase};

#[derive(Serialize)]
pub struct CustomerResponse {
    pub id: String,
}

pub async fn create_customer(
    State(state): State<AppState>,
    Json(input): Json<CreateCustomerInDTO>,
) -> Result<(StatusCode, Json<CustomerResponse>), (StatusCode, Json<ErrorResponse>)> {
    let use_case = CreateCustomerUseCase {
        repository: state.repository.clone(),
    };
    match use_case.execute(input).await {
        Ok(customer) => Ok((
            StatusCode::CREATED,
            Json(CustomerResponse { id: customer.id().as_str().to_string() }),
        )),
        Err(errors) => Err(error_response(StatusCode::BAD_REQUEST, &errors)),
    }
}
```

> `errors` é **sempre a lista completa** de `DomainError` acumulados pelos VOs — nunca `errors[0]` (§5.1 regra 3).

## Find by id — 200 / 404

```rust
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use shared_kernel::{DomainError, DomainErrors};
use uuid::Uuid;

use crate::AppState;
use crate::modules::customers::application::GetCustomerByIdUseCase;

pub async fn find_customer_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<CustomerResponse>), (StatusCode, Json<ErrorResponse>)> {
    let query = GetCustomerByIdUseCase {
        repository: state.repository.clone(),
    };
    match query.execute(id).await {
        Ok(Some(customer)) => Ok((
            StatusCode::OK,
            Json(CustomerResponse { id: customer.id().as_str().to_string() }),
        )),
        Ok(None) => Err(error_response(
            StatusCode::NOT_FOUND,
            &DomainErrors::single(DomainError::new("customer not found")),
        )),
        Err(errors) => Err(error_response(StatusCode::BAD_REQUEST, &errors)),
    }
}
```

## 500 — erros internos

Adapters nunca deixam sqlx vazar para o handler: erros de infraestrutura viram `AppError::Internal` (shared-kernel) e são convertidos em `500 { "errors": ["internal error"] }` por um error handler global — sem expor detalhes internos ao cliente.

## NO FAZER

- ❌ Validar VOs ou construir entidades no handler — isso é do use case (`core-use-case-rs`).
- ❌ Chamar `sqlx` / `PgPool` em `interfaces/http` — persistência só em `infrastructure` (`backend-data-rs`).
- ❌ Retornar `Json<serde_json::Value>` genérico quando um struct tipado resolve (perde segurança de tipos e OpenAPI).
- ❌ Retornar só `errors[0]` ou `message` única quando o domínio devolveu várias.
- ❌ Retornar `500` com mensagens de infraestrutura (stack trace, SQL) no corpo.
- ❌ Lógica de mapeamento duplicada por handler — reutilizar `error_response`.
