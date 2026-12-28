# Dioxus — Padrão de Testes E2E de Contrato

## Setup

- Sem Postgres/device: stub HTTP em **Axum** na porta efêmera `127.0.0.1:0`.
- Base URL injetada em `ApiClient::new(base_url, token_provider, invalidator, retry_policy)` / `AppServices`.
- `RetryPolicy` com atraso zero para testes rápidos e determinísticos.
- `SessionManager` + `InMemorySessionStorage` reais; `ApiClient`/adapters reais (sem runtime Dioxus).

## Exemplo — login `401` preserva erros sem invalidar sessão

```rust
#[tokio::test]
async fn login_invalid_preserves_errors_and_session() {
    let (base_url, state) = spawn_stub().await; // Axum em 127.0.0.1:0
    let services = services_for(&base_url);
    let errors = services.login.execute(LoginInDTO { email: "a@b.com".into(), password: "x".into() }).await.unwrap_err();
    assert!(errors.iter().any(|e| e.message().contains("invalid credentials")));
    assert!(!services.session.snapshot().is_authenticated());
}
```

## Fluxos obrigatórios

1. Login `200`/`401` (erros preservados, sem invalidar sessão) e `401` autenticado limpando sessão.
2. Logout `204` (sem parse de corpo).
3. Retry `503→200` em GET; sem retry em `400/404`.
4. Perfil `GET/PUT /api/me` (erros múltiplos preservados).
5. Projetos: listagem filtrada/paginada, detalhe, criação `201`, edição `200` e erros `400/404`.
6. Showcase público sem `Authorization`: galeria/filtros/detalhe/`400`/`404`.

## DoD

- E2E verde antes de fechar épico (`skills-standards.md` §Epic DoD); guias de guard em unit/render (`test-dioxus-unit-rs`).
