---
name: backend-dioxus-api-client-rs
stack: rust
description: Cliente HTTP tipado do app Dioxus 0.7 consumindo o contrato da API com Result<_, ApiError>, retry policy e cache de leituras públicas. Usar quando o pedido envolver API client mobile Dioxus, repository HTTP, reqwest tipado, retry, ou integração com o backend.
---

# Backend Dioxus — API Client

## Overview

Cliente HTTP tipado (`services/api_client.rs`) para o app Dioxus consumir a API Axum, mapeando `{ "errors": [...] }` para `ApiError` preservando a lista completa (RN-008), com retry de GET em `5xx`/timeout e cache opcional de leituras públicas.

## Config

- Centralizado em `services/api_client.rs`; gateways HTTP em `features/<bc>/infrastructure/`.
- Usa `reqwest` (json + rustls-tls) — padrão do workspace.
- DTOs do contrato **espelhados** em `features/<bc>/application/dto.rs` com `serde` (não importam o crate `api`); mapeiam para entidades/VOs de domínio; `shared_kernel` fornece `DomainResult`/`DomainErrors`.
- `ApiError` distingue `Network`, `Timeout`, `Parse`, `Unauthorized(Vec<String>)` e `External(Vec<String>)`; nunca colapsar `errors` para uma única mensagem.
- Base URL injetável (`ApiClient::new`) e `from_env()` com `DUX_API_BASE_URL` (`option_env!`) + fallback `http://localhost:4000`.
- `Bearer` injetado via porta `TokenProvider` apenas em rotas autenticadas; `401` de requisição autenticada chama `SessionInvalidatorPort`; `401` do login apenas retorna os erros (cliente sem token/invalidator).
- `204` tratado sem parse de JSON (logout).

## Exemplo

```rust
#[derive(serde::Deserialize)]
struct ApiErrorBody {
    errors: Vec<String>,
}

async fn parse_customer_dto(resp: reqwest::Response) -> Result<CustomerOutDTO, ApiError> {
    let status = resp.status();
    let text = resp.text().await.map_err(|e| ApiError::Network(e.to_string()))?;
    if status.is_success() {
        serde_json::from_str(&text).map_err(|_| ApiError::Parse)
    } else {
        let body: ApiErrorBody = serde_json::from_str(&text)
            .unwrap_or(ApiErrorBody { errors: vec![format!("HTTP {}", status.as_u16())] });
        if status.as_u16() == 401 {
            Err(ApiError::Unauthorized(body.errors))
        } else {
            Err(ApiError::External(body.errors))
        }
    }
}
```

## Retry / Caching

- Retry com backoff exponencial + jitter apenas em GET para `5xx`/timeout (máx. 2), atraso injetável para testes; `4xx` nunca repete.
- Cache em memória (TTL/limite) apenas para leituras públicas do Showcase; invalidar/resetar entre testes.

## References

- `references/api-client-pattern.md` — contrato de `ApiError`, retry e integração com ports.

## Global Standards

- Consultar `../skills-standards.md`.
