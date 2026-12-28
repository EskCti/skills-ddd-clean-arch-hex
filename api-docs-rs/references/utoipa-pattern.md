# OpenAPI / Swagger com utoipa — Axum

Documenta a API a partir dos **DTOs tipados** e **handlers finos** (`backend-controller-rs`), sem duplicar contratos.

## 1. Dependências

```toml
[dependencies]
utoipa = { version = "5", features = ["axum_extras"] }
utoipa-swagger-ui = { version = "9", features = ["axum"] }
# Opcional: registrar rotas + OpenAPI juntos
utoipa-axum = "0.2"
```

> Ajuste as versões ao lockfile do workspace. `utoipa-swagger-ui` precisa da feature `axum`.

## 2. DTOs com `ToSchema`

```rust
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateCustomerInDTO {
    #[schema(example = "Ana", min_length = 2)]
    pub name: String,
    #[schema(example = "ana@example.com", format = "email")]
    pub email: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CustomerResponse {
    #[schema(example = "0f8fad5b-d9cb-469f-a165-70867728950e")]
    pub id: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorResponse {
    pub errors: Vec<String>,
}
```

## 3. Handler anotado

```rust
use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;

use crate::AppState;
use crate::modules::customers::application::{CreateCustomerInDTO, CreateCustomerUseCase};

#[utoipa::path(
    post,
    path = "/customers",
    tag = "customers",
    request_body = CreateCustomerInDTO,
    responses(
        (status = 201, description = "Cliente criado", body = CustomerResponse),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
    )
)]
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

## 4. `ApiDoc`

```rust
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    info(title = "Customers API", version = "1.0.0"),
    paths(create_customer, find_customer_by_id),
    components(schemas(CreateCustomerInDTO, CustomerResponse, ErrorResponse))
)]
pub struct ApiDoc;
```

## 5. Swagger UI no router Axum

```rust
use axum::Router;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

pub fn router(state: AppState) -> Router {
    Router::new()
        .merge(customers_routes())
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .with_state(state)
}
```

Em produção, proteja o `/docs` (auth/rede interna) ou desabilite por feature flag.

## 6. JWT (Bearer)

Declare o security scheme no `ApiDoc` e aplique nas rotas protegidas:

```rust
#[derive(OpenApi)]
#[openapi(
    info(title = "Customers API", version = "1.0.0"),
    paths(create_customer, find_customer_by_id),
    components(
        schemas(CreateCustomerInDTO, CustomerResponse, ErrorResponse),
        security_schemes(
            ("bearer_auth" = (type = "http", scheme = "bearer", bearer_format = "JWT"))
        )
    ),
    security(("bearer_auth" = []))
)]
pub struct ApiDoc;
```

> A sintaxe de `security_schemes` segue a versão do utoipa; confirme na doc da crate ao atualizar.

## 7. Alternativa: `utoipa-axum` (`OpenApiRouter`)

```rust
use utoipa_axum::{router::OpenApiRouter, routes};
use utoipa_swagger_ui::SwaggerUi;

let (router, api) = OpenApiRouter::new()
    .routes(routes!(create_customer, find_customer_by_id))
    .split_for_parts();

let app = router.merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", api));
```

Útil quando as rotas e o `ApiDoc` devem ser registrados juntos, sem manter listas de `paths(...)` manualmente.

## Checklist

- [ ] `ToSchema` em todos os DTOs usados em request/response (inclui `ErrorResponse`).
- [ ] `#[utoipa::path]` em cada handler, com `tag` do BC.
- [ ] `ErrorResponse` documentado em 400/404/500.
- [ ] `ApiDoc` com `paths` + `components(schemas(...))`.
- [ ] Swagger em `/docs` protegido ou desabilitado em produção.
- [ ] `cargo test` + `cargo clippy` verdes.

## NO FAZER

- ❌ Documentar `Json<serde_json::Value>` — use structs tipados.
- ❌ Divergir o schema do contrato real (DTO/handler é a fonte de verdade).
- ❌ Expor `/docs` sem auth em produção.
- ❌ Duplicar schema manualmente em vez de derivar com `ToSchema`.
