---
name: test-dioxus-e2e-rs
stack: rust
description: Testes E2E de contrato do app Dioxus 0.7 contra stub HTTP local (Axum em porta efêmera), sem Postgres/device — login/perfil/projetos/showcase, retry e erros `{errors:[...]}`. Usar quando o pedido envolver testes E2E mobile, fluxo crítico, ou validação de integração do app.
---

# Test Dioxus — E2E

## Overview

Testes E2E de contrato do app Dioxus (login, perfil, dashboard/projetos, showcase) usando `ApiClient`/adapters/`SessionManager` reais contra um **stub Axum local em porta efêmera**, com retry de atraso zero. Sem runtime Dioxus, Postgres ou device.

## Config

- Local: `crates/mobile-dioxus/tests/e2e_flows.rs` (dev-deps `axum`, `tower`, `http-body-util`, `tokio`).
- Stub Axum em `127.0.0.1:0` (porta efêmera), base URL injetada em `ApiClient::new`.
- `RetryPolicy` com atraso zero; `SessionManager` + `InMemorySessionStorage` reais.
- Guards e decisões de rota ficam em unit/render tests (`test-dioxus-unit-rs`), não no E2E de contrato.
- Verificar contratos: `{ "errors": [...] }` preservado como lista completa (RN-008); `204` sem corpo no logout.

## Fluxos críticos obrigatórios

1. Login `200` (guarda sessão) e `401` (erros preservados, sem invalidar sessão existente).
2. `401` autenticado limpa a sessão; logout `204` limpa sessão e chama o endpoint.
3. Retry `503→200` em GET (máx. 2) e sem retry em `400/404`.
4. Perfil: `GET/PUT /api/me` refletindo sessão e preservando erros múltiplos.
5. Projetos: dashboard de saúde, listagem filtrada/paginada, detalhe por id, criação `201`, edição `200` (datas vazias → `null`, `description` preservada, `status` só se alterado) e erros `400/404`.
6. Showcase público sem `Authorization`: galeria/filtros/paginação, detalhe e erros `400/404`.

## Global Standards

- Consultar `../skills-standards.md` §Epic DoD (E2E verde antes de fechar épico).
