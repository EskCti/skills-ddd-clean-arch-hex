# Stack: Microserviço Axum (Rust) + App Mobile Dioxus (Rust)

**Combinação**: Backend Rust (Axum + sqlx + Postgres) · Mobile Rust (Dioxus, iOS + Android) · **sem frontend web**.

**Pré-requisitos**: [Tutorial 01 — Análise e Planejamento](../01-pipeline-discovery-planning.md) · [Tutorial 02 — Hub Full-Stack](../02-fullstack-project-setup.md) · Rust toolchain, Dioxus CLI (`dx` 0.7.x), Android SDK/NDK e/ou Xcode.

**Quando usar**: API REST em Rust consumida por um app mobile **100% Rust**, compartilhando `shared-kernel` e DTOs. Para a variante com web, veja [Rust + Leptos + Flutter](./rust-leptos-flutter.md).

> **Layout backend**: [`config-shared-core-rs/references/rust-namespace-layout.md`](../../../config-shared-core-rs/references/rust-namespace-layout.md)
> **Layout mobile**: [`config-mobile-dioxus-rs/references/dioxus-namespace-layout.md`](../../../config-mobile-dioxus-rs/references/dioxus-namespace-layout.md)
> **Bootstrap mobile**: [`config-mobile-dioxus-rs/references/mobile-bootstrap-pattern.md`](../../../config-mobile-dioxus-rs/references/mobile-bootstrap-pattern.md)

> **Formato de tasks**: use **Agent** (`display_name`) + **Prompt** em cada task do backlog (`req-agile-planning`).

**Agents desta stack**: `Requirement Discovery` → `DDD Modeling` → `Agile Planning` → `Config Project (Rust)` → `Config SQLx (Rust)` → `Config Shared Core (Rust)` → `Config Mobile Dioxus (Rust)` → `Config Docker (Rust)` → `Config CI/CD (Rust)` → `Config Dioxus CI/CD (Rust)` → `Config AGENTS.md` → `Core * (Rust)` + `Core Dioxus * (Rust)` + `Backend * (Rust)` + `Backend Dioxus API Client (Rust)` → `Unit Tests (Rust)` / `E2E Tests (Rust)` / `Test Dioxus Unit (Rust)` / `Test Dioxus E2E (Rust)` → `API Docs (Rust / utoipa)`.

---

## Etapa 0 — Análise e planejamento (não pule)

Para um projeto novo, descreva o produto; para um legado, informe o caminho/URL. Prompts:

1. **`Requirement Discovery`**
   > Analise `<path/URL ou descrição>` e gere `docs/discovery/<sistema>/requirements.md`, `ddd-analysis.md` e `screens.md`. Registre regras de negócio e dúvidas/pendências.
2. **`DDD Modeling`**
   > A partir do discovery, gere `docs/modeling/<projeto>/ddd-strategic-model.md` e `ddd-tactical-model.md`, incluindo **Apresentação — Mobile** por BC.
3. **`Agile Planning`**
   > Gere `docs/planning/<projeto>/delivery-profile.md` (backend Axum + mobile Dioxus) e `backlog.md` com épicos = BCs, stories com critérios e tasks por camada com **Agent + Prompt**.

Valide o [checklist antes do código](../README.md#checklist-antes-do-código) antes de seguir.

---

## Etapa 1 — Bootstrap do microserviço (Axum)

### 1.1 Workspace + API

**Agent:** `Config Project (Rust)`

> Crie o workspace Cargo com `shared-kernel` e `api` (Axum), layout modular por BC, docker-compose dev e `.env.example`.

```bash
node config-project-rs/scripts/project-init-rs.mjs --project-name=customers-api --target=.
cp .env.example .env
docker compose up -d
cargo test -p shared-kernel
cargo run -p api          # health em http://localhost:4000/health
```

### 1.2 Postgres + migrations

**Agent:** `Config SQLx (Rust)`

> Configure `sqlx`/migrations em `migrations/` e o `DATABASE_URL` para o Postgres do docker-compose.

```bash
sqlx migrate add create_customers
sqlx migrate run
```

### 1.3 Docker + CI/CD

**Agents:** `Config Docker (Rust)` · `Config CI/CD (Rust)` · `Config Dioxus CI/CD (Rust)`

> Gere Dockerfile multi-stage do `api` e o workflow CI (fmt, clippy, test, coverage ≥95% domain+app). O `memory-check` roda em schedule/labels `epic`/`release`/`memory-check`.

### 1.4 Contexto para agentes

**Agent:** `Config AGENTS.md`

> Gere `AGENTS.md` na raiz e em `crates/api`, `crates/mobile-dioxus` e `crates/shared-kernel` com papel, stack, layout, comandos e skills aplicáveis.

---

## Etapa 2 — Bootstrap do app mobile Dioxus

**Agent:** `Config Mobile Dioxus (Rust)`

> Crie `crates/mobile-dioxus` no workspace, com Clean Architecture por feature, `Dioxus.toml`, entrypoints e `DUX_API_BASE_URL` apontando para a API.

Se o agent não gerar o scaffold, siga [`mobile-bootstrap-pattern.md`](../../../config-mobile-dioxus-rs/references/mobile-bootstrap-pattern.md):

```bash
cargo new --lib crates/mobile-dioxus
# Cargo.toml: crate-type = ["lib", "cdylib", "staticlib"]; features default/desktop/mobile; adicionar ao [workspace].members
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
cargo install dioxus-cli --version 0.7.10 --locked   # ou binário dx 0.7.10
```

Configuração (compile-time via `option_env!`; exporte antes do build):

```bash
DUX_API_BASE_URL=http://10.0.2.2:4000   # Android emulator
# iOS simulator / desktop: http://localhost:4000
```

No backend, libere CORS para a origem de dev do web/desktop se necessário (mobile nativo não sofre CORS). Depois, monte o shell:

- **Agent:** `Core Dioxus State (Rust)` — stores/sessão.
- **Agent:** `Core Dioxus Navigation (Rust)` — rotas tipadas e guards.
- **Agent:** `Core Dioxus Widget (Rust)` — widgets reutilizáveis.

Validação no host: `cargo test -p mobile-dioxus` e `bash scripts/check-mobile-boundaries.sh`; build nativo: `(cd crates/mobile-dioxus && dx build --platform android --features mobile)`.

---

## Etapa 3 — BC Customers no backend (inside-out)

Crie o módulo e siga a ordem de camadas:

| Ordem | Task | Agent | Prompt curto |
|-------|------|-------|--------------|
| 1 | `infra:setup` | `Config New Module (Rust)` | "Crie o BC Customers em `modules/customers` com camadas domain/application/infrastructure/interfaces." |
| 2 | `domain:vo` | `Core Value Object (Rust)` | "Crie `CustomerName` e `Email` com validação acumulando `DomainErrors`." |
| 3 | `domain:entity` | `Core Entity (Rust)` | "Crie `Customer` com `try_new` combinando os VOs e `DomainResult`." |
| 4 | `domain:repository` | `Core Repository (Rust)` | "Crie o port `CustomerRepository` (`save`, `find_by_id`, `find_by_email`)." |
| 5 | `app:dto` | `Core DTO (Rust)` | "Crie `CreateCustomerInDTO` e `CustomerOutDTO` (serde)." |
| 6 | `app:usecase` | `Core Use Case (Rust)` | "Crie `CreateCustomerUseCase` e `GetCustomerByIdUseCase` retornando `DomainResult`." |
| 7 | `app:query` | `Core Query CQRS (Rust)` | "Crie a query de listagem read-only." |
| 8 | `infra:persistence` | `Backend Data (Rust)` | "Implemente `CustomerSqlxRepository` mapeando sqlx → `DomainError`." |
| 9 | `infra:migration` | `Config SQLx (Rust)` | "Crie a migration `customers` e rode `sqlx migrate run`." |
| 10 | `interface:controller` | `Backend Controller (Rust)` | "Crie handlers Axum com `ErrorResponse` tipado e `StatusCode` (lista completa de erros)." |
| 11 | `interface:docs` | `API Docs (Rust / utoipa)` | "Gere OpenAPI/Swagger em `/docs` a partir dos DTOs e handlers." |

Paths esperados: `crates/api/src/modules/customers/{domain,application,infrastructure,interfaces/http}`.

---

## Etapa 4 — Feature Customers no app Dioxus

No crate `crates/mobile-dioxus/src/features/customers/`:

| Camada | Agent | Prompt curto |
|--------|-------|--------------|
| Domain (VO/Entity) | `Core Value Object (Rust)` / `Core Entity (Rust)` | "Crie VOs e `Customer` em `features/customers/domain`, sem deps Dioxus." |
| Application (UseCase) | `Core Use Case (Rust)` | "Crie `CreateCustomer`/`ListCustomers` em `features/customers/application` usando `DomainResult`." |
| Port | `Core Repository (Rust)` | "Crie o port `CustomerRepository` em `features/customers/domain/ports`." |
| Infra HTTP | `Backend Dioxus API Client (Rust)` | "Implemente o repository com `reqwest`/`ApiError` → `DomainResult`, lendo `DUX_API_BASE_URL`." |
| State | `Core Dioxus State (Rust)` | "Crie o store de customers com loading/erro." |
| Navigation | `Core Dioxus Navigation (Rust)` | "Adicione rotas `/customers` e `/customers/new`." |
| UI | `Core Dioxus Screen (Rust)` + `Core Dioxus Widget (Rust)` | "Crie `CustomerListScreen` (lista completa de erros) e widgets reutilizáveis." |
| Native (opcional) | `Core Dioxus Native Access (Rust)` | "Abstraia câmera/GPS/storage via ports com mocks." |
| Testes | `Test Dioxus Unit (Rust)` / `Test Dioxus E2E (Rust)` | "Cubra domain+app ≥95% e o fluxo login/listagem/CRUD." |

> Regra: **nenhuma** chamada HTTP ou regra de negócio no `#[component]` — a tela só consome o use case/estado.

---

## Etapa 5 — Qualidade e entrega

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo llvm-cov -p api --lib --summary-only --fail-under-lines 95 \
  --ignore-filename-regex '(infrastructure|interfaces)'
cargo llvm-cov -p mobile-dioxus --lib --summary-only --fail-under-lines 95 \
  --ignore-filename-regex '(infrastructure|presentation|services|navigation|widgets|shared|app\.rs|main\.rs)'
bash scripts/check-mobile-boundaries.sh
bash scripts/check-memory-rs.sh
(cd crates/mobile-dioxus && dx build --platform android --features mobile)
```

**Definition of Done do épico**: unit ≥95% domain+app, E2E do fluxo crítico, CI verde (e `memory-check` em Rust), `AGENTS.md` atualizado e commits atômicos (`git-organized-commits`).

---

## EP-000 — exemplo no backlog

```markdown
## EP-000: [TECH] Bootstrap do Microserviço + App Mobile

- [ ] `infra:setup`     → **Agent:** `Config Project (Rust)`
- [ ] `infra:migration` → **Agent:** `Config SQLx (Rust)`
- [ ] `domain:shared`   → **Agent:** `Config Shared Core (Rust)`
- [ ] `infra:setup`     → **Agent:** `Config Mobile Dioxus (Rust)`
- [ ] `infra:docker`    → **Agent:** `Config Docker (Rust)`
- [ ] `infra:cicd`      → **Agent:** `Config CI/CD (Rust)`
- [ ] `infra:cicd`      → **Agent:** `Config Dioxus CI/CD (Rust)`
- [ ] `infra:context`   → **Agent:** `Config AGENTS.md`
```

---

## Árvore final esperada

```
project-root/
├── Cargo.toml                     # workspace
├── AGENTS.md                      # mapa + convenções + comandos
├── docker-compose.yml
├── migrations/                    # sqlx
├── docs/
│   ├── discovery/<sistema>/
│   ├── modeling/<projeto>/
│   └── planning/<projeto>/backlog.md
├── crates/
│   ├── shared-kernel/             # DomainResult, Entity, VO, UseCase
│   ├── api/                       # Axum (:4000)
│   │   └── src/modules/customers/{domain,application,infrastructure,interfaces}
│   └── mobile-dioxus/             # Dioxus 0.7 (iOS + Android via WebView; desktop dev)
│       ├── src/features/customers/{domain,application,infrastructure,presentation}
│       └── assets/style.css       # CSS estático (exceção ao Tailwind do web)
```
> Builds nativos via `dx` geram artefatos em `target/dx` (sem pastas `android/`/`ios/` versionadas).

---

## Prompt de kickoff (copiar/colar)

> Tenho o backlog em `docs/planning/<projeto>/backlog.md`. Quero um **microserviço Axum (Rust) + Postgres (sqlx)** e um **app mobile Dioxus (iOS + Android)** no mesmo workspace Cargo, compartilhando `shared-kernel` e DTOs, com Docker e CI/CD desde o bootstrap.
> Siga a stack `docs/tutorial/stacks/rust-axum-dioxus.md`: `Config Project (Rust)` → `Config SQLx (Rust)` → `Config Shared Core (Rust)` → `Config Mobile Dioxus (Rust)` → `Config Docker (Rust)` + `Config CI/CD (Rust)` + `Config Dioxus CI/CD (Rust)`.
> Depois implemente o BC Customers inside-out no backend e a feature Customers no mobile, com testes e `api-docs-rs`.

---

## Checklist

- [ ] Análise + modelagem + `backlog.md` com Agent/Prompt por task.
- [ ] Workspace Axum + `shared-kernel` + `/health` + Postgres.
- [ ] `crates/mobile-dioxus` no workspace com `DUX_API_BASE_URL` e CORS liberado.
- [ ] BC Customers backend: VO → Entity → Repository → DTO → UseCase → Adapter → Controller.
- [ ] Feature Customers mobile: domain → usecase → repository HTTP → state → screen.
- [ ] `api-docs-rs` servindo `/docs` (opcional, recomendado).
- [ ] `test-unit-rs` + `test-e2e-rs` + `test-dioxus-unit-rs` + `test-dioxus-e2e-rs`.
- [ ] `AGENTS.md` gerado/atualizado.
- [ ] CI verde + `memory-check` no fechamento do épico.
- [ ] Commits atômicos (`git-organized-commits`).

---

## Próximos passos

- [Rust + Leptos + Flutter](./rust-leptos-flutter.md) — variante com web admin.
- [Rust + Vue + Flutter](./rust-vue-flutter.md) — variante com frontend Vue.
- [Hub Full-Stack](../02-fullstack-project-setup.md) e [Fluxo requisito → dev](../../guides/workflow-req-to-dev.md).
- Matriz completa: [`config-project-fullstack/references/fullstack-stack-matrix.md`](../../../config-project-fullstack/references/fullstack-stack-matrix.md).
