---
name: api-docs-rs
stack: rust
description: Documentar a API Axum com OpenAPI/Swagger via utoipa — derivar schemas dos DTOs, anotar handlers e publicar /docs. Usar quando o pedido envolver OpenAPI, Swagger, contrato de API, documentação de endpoints ou geração de cliente tipado.
---

# API Docs (Rust / utoipa)

## Overview

Gerar **OpenAPI 3** a partir dos DTOs e handlers Axum e servir **Swagger UI** em `/docs`. A fonte de verdade continua sendo os structs tipados (`core-dto-rs`) e os handlers finos (`backend-controller-rs`).

## Guidelines

- Ler `references/utoipa-pattern.md` antes de implementar.
- Aplicar `#[derive(ToSchema)]` nos DTOs de entrada/saída e no `ErrorResponse`.
- Anotar cada handler com `#[utoipa::path(...)]` (`method`, `path`, `tag`, `request_body`, `responses`).
- Registrar `paths` e `components(schemas(...))` no `ApiDoc` (`#[derive(OpenApi)]`).
- Servir Swagger UI em `/docs`; em produção, proteger ou desabilitar.
- Para JWT, declarar o security scheme Bearer no `ApiDoc` e marcar as rotas protegidas.
- Não documentar `Json<serde_json::Value>` — use structs tipados (ver `handler-pattern-rs.md`).

## Workflow

1. Adicionar as crates `utoipa`, `utoipa-swagger-ui` (feature `axum`) e, opcionalmente, `utoipa-axum`.
2. Derivar `ToSchema` nos DTOs usados em request/response.
3. Anotar handlers com `#[utoipa::path]`, agrupando por `tag` do BC.
4. Montar `ApiDoc` e `SwaggerUi` no `api::router`.
5. `cargo test` + `cargo clippy` verdes e validar `/docs`.

## References

- `references/utoipa-pattern.md` — deps, derives, `ApiDoc`, Swagger UI e segurança.
- `../backend-controller-rs/references/handler-pattern-rs.md` — handler tipado.
- `../core-dto-rs/references/dto-pattern-rs.md` — DTOs de entrada/saída.

## Global Standards

- Consultar `../skills-standards.md` seção **Rust** e §5.1 (lista completa de erros).
