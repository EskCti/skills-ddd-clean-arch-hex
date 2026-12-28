# Dioxus Mobile — Layout modular e namespaces (Clean Architecture)

Referência obrigatória para **todos** os skills `-dioxus-rs` de mobile.

## Princípio: camadas sim, redundância não

Organize por **Bounded Context** (módulo) e **camada arquitetural**. O tipo principal vive na camada — **não** repita o nome do agregado como submódulo.

| Evitar (redundante) | Usar (profissional) |
|---------------------|---------------------|
| `features::customers::domain::customer::Customer` | `features::customers::domain::Customer` |
| `features::customers::presentation::customer_list::CustomerListScreen` | `features::customers::presentation::CustomerListScreen` |
| lógica de negócio em `#[component]` | use case em `application/` |
| DTO do backend importado direto na screen | use case retorna entidade de domínio |

## Árvore padrão por Bounded Context

```
mobile-dioxus/src/
├── lib.rs
├── main.rs                 # launch sob feature desktop/mobile; fallback no host
├── app.rs                  # App raiz (Router + providers + auth store)
├── features/
│   └── customers/
│       ├── domain/         # entidade + VOs + ports (sem Dioxus/reqwest)
│       ├── application/    # use cases + DTOs (sem Dioxus/reqwest)
│       ├── infrastructure/ # gateways HTTP (reqwest) + platform bridges
│       └── presentation/   # screens + widgets do BC
├── widgets/                # componentes reutilizáveis (ErrorList, LoadingState, ...)
├── navigation/             # dioxus-router (rotas tipadas, guards, shell)
├── services/               # api_client (reqwest), registry/composition root
└── shared/                 # auth store, helpers de erro, utils
assets/style.css            # CSS estático (exceção documentada ao Tailwind do web)
tests/render_screens.rs     # render tests com dioxus-ssr + VirtualDom
tests/e2e_flows.rs          # E2E de contrato contra stub Axum (sem Postgres/device)
```

## Regras de arquivo

| Regra | Detalhe |
|-------|---------|
| Um componente por arquivo | `customer_list_screen.rs` → `CustomerListScreen` |
| Pasta BC | kebab-case |
| Módulo Rust | snake_case |
| Screens | container (hook/use case/signals) + componente apresentacional com props para render test |
| Widgets | `#[component]` em `widgets/` |
| Domain/Application | **sem** import `dioxus::*` nem `reqwest` |
| DTO | em `application/dto.rs` com `serde`, espelhando o contrato HTTP e mapeando para `domain` |

## Integração com shared-kernel

- `shared_kernel::DomainResult<T>` / `DomainErrors` (lista completa de erros — RN-008) compartilhado entre o app e a API (`config-fullstack-rust-rs`).
- `Result` do domínio **não** vaza para DTOs; o adapter converte `ApiError`/DTO ↔ domínio.
- Platform bridges viram ports em `domain/ports/` + impl em `services/`.

## Anti-patterns

- Imports `dioxus::*` ou `reqwest` em `domain/` ou `application/`.
- Screens gerenciando estado global manualmente (usar `core-dioxus-state-rs`).
- Chamar `reqwest` direto dentro da screen (usar repository port).
- Strings soltas de rota/navegação (usar rotas tipadas de `core-dioxus-navigation-rs`).
