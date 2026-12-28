# Dioxus — Contrato do API Client

## Tipos

```rust
pub enum ApiError {
    Network(String),
    Timeout,
    Parse,
    Unauthorized(Vec<String>), // 401 preservando { errors: [...] }
    External(Vec<String>),     // demais erros preservando { errors: [...] }
}
```

## Regras

- **Nunca** colapsar a lista `{ errors: [...] }` para um único `message` — preservar a lista completa (RN-008).
- Mapear `401` → `Unauthorized(Vec<String>)`; em requisição autenticada (com Bearer token) acionar `SessionInvalidatorPort`; em login (cliente sem token/invalidator) apenas retornar os erros.
- Retry: apenas GET para `5xx`/timeout com backoff exponencial + jitter (máx. 2), atraso injetável; `4xx` sem retry.
- Tratar `204` sem parse de JSON (logout).
- Caching: em memória (TTL/limite) apenas para leituras públicas; invalidar em escrita.

## Integração com ports

- Repository port (`domain/ports.rs` ou `domain/ports/<...>.rs`) é implementado pelo adapter HTTP em `features/<bc>/infrastructure/`, convertendo `ApiError` → `shared_kernel::DomainResult`.
