[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
# skills-ddd-clean

Coleção de skills para agentes de IA com foco em **Domain-Driven Design (DDD)** e **Clean Architecture**, pensada para padronizar a arquitetura e a forma de implementação em múltiplos projetos.

Este repositório foi desenhado para ser reutilizado como **Git submodule** em outros repositórios, permitindo compartilhar a mesma base de skills entre times e produtos.

## Propósito

O objetivo é oferecer um conjunto de instruções reutilizáveis para agentes que cubra, de ponta a ponta:

- análise de sistemas legados e planejamento ágil com DDD (`req-*`);
- bootstrap de projetos full-stack com backend, frontend web e mobile (`config-project-fullstack`);
- Docker e CI/CD integrados ao setup do projeto (`config-docker`, `config-cicd`);
- modelagem de domínio com **Entidades**, **Value Objects** e **Domain Services**;
- camada de aplicação com **Use Cases**, **DTOs** e **Controllers**;
- persistência e integração com **Prisma**, **JPA** ou **EF Core**;
- leitura com **CQRS (Query side)**;
- frontend e mobile com **Clean Architecture completa** (entity → use case → repository → page/screen);
- **Tailwind CSS** como padrão de estilização em todos os frontends web (ver `skills-standards.md` §4.1);
- **testes unitários ≥95%** (`test-unit-*`) e **E2E de fluxos críticos** (`test-e2e-*`);
- **contexto de agente** (AGENTS.md) na raiz e por submódulo/microserviço (`config-agents-md`);
- padronização de nomenclatura e estrutura de código.

## Documentação de referência

- [Como usar (comece aqui)](#como-usar-comece-aqui) — fluxo por fase, prompts de exemplo e exemplo Rust (Axum + Dioxus).
- [Agentes prontos (opencode)](docs/guides/agents.md) — agentes de papel (`ddd-lead`, analista, arquiteto, planejador, implementador, revisor) e instalação.
- [Inventário de Skills](docs/guides/skills-inventory.md) — levantamento por categoria, stack e papel.
- [Fluxo Requisito → Análise → Planejamento → Desenvolvimento](docs/guides/workflow-req-to-dev.md) — como encadear as skills da descoberta à entrega.
- [Fluxo de Análise Especialista (`analyse/*`)](docs/guides/analysis-expert-flow.md) — como os agentes sempre consultam as skills especialistas.

## Tutoriais

Guias em [`docs/tutorial/`](docs/tutorial/README.md):

| # | Tutorial | Quando usar |
|---|----------|-------------|
| [01](docs/tutorial/01-pipeline-discovery-planning.md) | Análise e Planejamento (`req-*`) | Sempre primeiro — gera `backlog.md` |
| [05](docs/tutorial/05-analise-greenfield.md) | Análise de Produto Novo (Greenfield) | Sem legado — elicitação, stakeholders, NFR, DDD, stories e DoR |
| [02](docs/tutorial/02-fullstack-project-setup.md) | **Hub Full-Stack** | Escolher backend + frontend + mobile após análise |
| — | [Stacks por combinação](docs/tutorial/README.md#fase-2--full-stack-escolher-combinação) | NestJS+Angular+Flutter, NestJS+Vue+Flutter, Axum+Leptos+Flutter, Spring+Vue, .NET+Angular+Android, etc. |
| [Rust + Dioxus](docs/tutorial/stacks/rust-axum-dioxus.md) | Microserviço Axum + app mobile Dioxus | Backend + mobile 100% Rust (sem web admin) |
| [03](docs/tutorial/03-implementacao-modulo.md) | Backend incremental (atalho) | Strangler Fig / só API |
| [04](docs/tutorial/04-ciclo-completo-openspec.md) | Ciclo OpenSpec | Legado → NestJS+Vue+Flutter (referência ou narrativa) |

**Ordem**: Análise (01) → Hub (02) → combinação em `stacks/` → OpenSpec (04, referência ou narrativa legado). Para API + mobile em Rust, siga [Rust + Dioxus](docs/tutorial/stacks/rust-axum-dioxus.md).

## Pilares Arquiteturais

As skills deste repositório seguem estes pilares:

- **Domain-Driven Design (DDD)**
- **Clean Architecture**
- **Separation of Concerns** entre domínio, aplicação, interface e infraestrutura
- **Padronização de contratos e nomenclatura** para previsibilidade do código
- **Reuso de decisões arquiteturais** em múltiplos repositórios

## Como usar (comece aqui)

As skills são **instruções para o agente** (Cursor/opencode/Claude/etc.), não comandos de um CLI. Você as aciona de três formas:

1. pelo `display_name` do agent (ex.: **Requirement Discovery**, **Core Entity (Rust)**);
2. citando a skill no chat (`@req-discovery`, "use a skill `config-project-rs`");
3. descrevendo a tarefa e deixando o agente selecionar a skill.

> **Regra de ouro**: análise antes de código. Nenhuma implementação começa sem `backlog.md` e sem o [checklist antes do código](docs/tutorial/README.md#checklist-antes-do-código).

### Fluxo mínimo (o que pedir → skill → saída)

| Fase | Quando | Skill principal | Exemplo de pedido | Saída |
|------|--------|-----------------|-------------------|-------|
| 1. Descoberta | legado: existe código; novo: sem código | `req-discovery` (legado) ou `requirements-elicitation` + `stakeholder-analysis` (novo) | "Analise `<path/URL>`..." / "Elicite requisitos do produto novo com entrevistas e stakeholders" | `docs/discovery/<sistema\|projeto>/...` |
| 2. Modelagem DDD | após discovery | `req-ddd-modeling` | "Modele BCs, entidades, VOs e context map a partir do discovery" | `docs/modeling/<projeto>/ddd-{strategic,tactical}-model.md` |
| 3. Planejamento | após modelagem | `req-agile-planning` | "Gere backlog por BC com Agent + Prompt por task" | `docs/planning/<projeto>/backlog.md` |
| 4. Bootstrap | antes do 1º BC | `config-project-fullstack` ou `config-project-rs` | "Crie o projeto com Docker e CI/CD desde o início" | workspace + `AGENTS.md` |
| 5. Implementação | por BC, inside-out | `core-*` → `backend-*` / `frontend-*` / `core-dioxus-*` | "Implemente `domain:entity` do BC Customers" | código + testes |
| 6. Qualidade | fim do épico | `test-unit-*`, `test-e2e-*`, `config-cicd-*` | "Rode o DoD do épico (coverage ≥95%, E2E, memory-check)" | PR verde |
| 7. Entrega | fim do épico | `git-organized-commits` | "Organize commits atômicos por área" | commits + PR |

As skills especialistas de `analyse/*` entram **dentro** das fases 1–3 (elicitação, stakeholders, legado, NFR, impacto etc.) — ver [fluxo de análise](docs/guides/analysis-expert-flow.md).

### Exemplo rápido: microserviço Rust + app mobile Rust

Stack: **Axum + sqlx/Postgres** no backend e **Dioxus (iOS + Android)** no mobile, compartilhando `shared-kernel`.

1. **Análise/planejamento** (uma vez):
   > "Use `req-discovery` no sistema `<path/URL>`, depois `req-ddd-modeling` e `req-agile-planning`. Gere o backlog com tasks por camada e Agent + Prompt."
2. **Bootstrap backend**:
   > "Use `config-project-rs` para o workspace Axum, `config-sqlx-rs` para migrations, `config-shared-core-rs` para o kernel e `config-docker-rs` + `config-cicd-rs` para Docker/CI."
3. **Bootstrap mobile**:
   > "Use `config-mobile-dioxus-rs` para criar `crates/mobile-dioxus` no mesmo workspace, com `DUX_API_BASE_URL` apontando para a API."
4. **BC Customers (backend, inside-out)**:
   > "Use `config-new-module-rs` e implemente `domain:vo`, `domain:entity`, `domain:repository`, `app:dto`, `app:usecase`, `infra:persistence` e `interface:controller` para Customers."
5. **Feature Customers (mobile)**:
   > "Em `features/customers`, use `core-value-object-rs`/`core-entity-rs`/`core-use-case-rs`, `backend-dioxus-api-client-rs` para o repository HTTP e `core-dioxus-state-rs` + `core-dioxus-navigation-rs` + `core-dioxus-screen-rs` para a tela."
6. **Qualidade**:
   > "Rode `test-unit-rs`, `test-e2e-rs`, `test-dioxus-unit-rs` e o DoD do épico; depois `git-organized-commits`."
7. **(Opcional) Documentação da API**:
   > "Use `api-docs-rs` para gerar OpenAPI/Swagger em `/docs`."

Passo a passo completo, com comandos, árvore de arquivos e prompts por skill: **[Microserviço Axum + Mobile Dioxus](docs/tutorial/stacks/rust-axum-dioxus.md)**.

> Produto novo (sem legado)? Troque a etapa 1 pelo fluxo do **[Tutorial 05 — Greenfield](docs/tutorial/05-analise-greenfield.md)** (elicitação → stakeholders → NFR → DDD → stories/DoR).

### Onde ficam os artefatos

- Análise: `docs/discovery/`, `docs/modeling/`, `docs/planning/`.
- Código: `crates/api/` (backend), `crates/mobile-dioxus/` (mobile), `crates/shared-kernel/`.
- Contexto do agente: `AGENTS.md` na raiz e por módulo (`config-agents-md`).
- Convenções: [`skills-standards.md`](skills-standards.md).

> Para projetos existentes, use `config-agents-md` no modo **preserve** e entre por mudanças OpenSpec — ver [workflow requisito → dev](docs/guides/workflow-req-to-dev.md).

### Agentes prontos (opencode)

Além das skills, o repositório traz **agentes de papel** em `.opencode/agent/` para orquestrar o fluxo:

| Agente | Papel |
|--------|-------|
| `ddd-lead` | orquestra análise → modelagem → planejamento → implementação → qualidade |
| `analysis-specialist` | requisitos/stakeholders/NFR/legado/greenfield (só `docs/`) |
| `domain-architect` | DDD, arquitetura, migração e topologia (só `docs/`) |
| `delivery-planner` | stories, priorização, rastreabilidade, DoR e backlog (`docs/`, `openspec/`) |
| `ddd-implementer` | implementação inside-out + testes |
| `quality-reviewer` | gate de qualidade/CI/review (read-only) |

> **Regra**: `ddd-lead` orquestra; os subagentes executam uma fase. Análise/planejamento **não escrevem código**; implementação **não inventa arquitetura**; revisão é **read-only**.

Use `ddd-lead` como agente principal **ou** acione um subagente com `@analysis-specialist`, `@domain-architect`, etc. Em outros projetos:

```bash
node scripts/install-agents.mjs --target=../meu-projeto
```

Detalhes, permissões e contrato: [`docs/guides/agents.md`](docs/guides/agents.md).

#### Exemplo 1 — Legado: do código ao backlog

```text
@analysis-specialist Analise o sistema legado em `/caminho/do/sistema` (ou URL).
Use a trilha de legado: req-discovery, legacy-code-analyzer, domain-model-extractor,
architecture-assessment e nfr-specialist. Gere docs/discovery/<sistema>/ com
requirements.md e ddd-analysis.md, registre dúvidas (T07) e não altere código.
```

```text
@domain-architect A partir de docs/discovery/<sistema>/, modele BCs, entidades, VOs e
context map. Avalie a arquitetura e, por ser legado, inclua estratégia de migração
(Strangler/ACL). Gere docs/modeling/<projeto>/.
```

```text
@delivery-planner A partir do modelo, gere stories com Given/When/Then, priorização
MoSCoW, matriz de rastreabilidade e DoR. Gere docs/planning/<projeto>/backlog.md com
Agent + Prompt por task.
```

```text
@ddd-implementer Implemente a task <ID> do backlog (BC <BC>, stack <stack>) seguindo
as skills da camada. Rode testes e coverage. Não invente arquitetura.
```

#### Exemplo 2 — Produto novo (greenfield): da ideia ao backlog

```text
@ddd-lead Quero criar o <produto> — <descrição em 1-2 frases>. É produto novo, sem
legado. Siga a trilha greenfield do Tutorial 05: elicitação + stakeholders + NFR →
DDD → stories/priorização/rastreabilidade/DoR → backlog. Pare em cada gate para eu
aprovar.
```

Ou, para controlar a fase de análise:

```text
@analysis-specialist Elicite requisitos do produto <nome> a partir de <notas/briefing>.
Monte stakeholders (poder × interesse), RNFs mensuráveis e requisitos RF/RNF/RN.
Gere docs/discovery/<projeto>/ e pergunte o que faltar em vez de assumir.
```

#### Exemplo 3 — Feature em projeto existente

```text
@ddd-lead Quero adicionar <feature> ao BC <BC> do projeto <nome>. Leia AGENTS.md e
docs/planning/<projeto>/backlog.md. Se a feature não estiver no backlog, atualize-o
(delivery-planner) antes de implementar; depois use ddd-implementer e quality-reviewer.
```

#### Exemplo 4 — Revisão antes do merge

```text
@quality-reviewer Revise a branch <branch> (ou PR #<n>) contra o backlog e o DoD do
épico. Verifique fronteiras de camada, Result/DomainResult, testes/coverage, E2E e CI.
Liste achados por severidade com arquivo:linha e dê um veredito. Não edite arquivos.
```

#### Como aprender a usar (trilha prática)

| Tempo | O que fazer | Onde |
|-------|-------------|------|
| 10 min | Leia esta seção + [`docs/guides/agents.md`](docs/guides/agents.md) | contrato e permissões |
| 30 min | Rode o fluxo greenfield com `@ddd-lead` em um produto fictício | [Tutorial 05](docs/tutorial/05-analise-greenfield.md) |
| 1 h | Rode a análise de legado com `@analysis-specialist` em um repo pequeno | [Tutorial 01](docs/tutorial/01-pipeline-discovery-planning.md) |
| 2 h | Implemente um BC com `@ddd-implementer` seguindo o backlog | [Rust + Dioxus](docs/tutorial/stacks/rust-axum-dioxus.md) (ou outra stack) |
| 15 min | Rode `@quality-reviewer` antes do merge e compare com o DoD | [skills-standards](skills-standards.md#epic-definition-of-done-todas-as-stacks) |

> Você **não precisa decorar skills**. Comece pelo `ddd-lead` e deixe ele escolher/delegar. Quando quiser controle fino, chame o subagente da fase (ex.: `@analysis-specialist`).

#### Dicas de prompt para agentes

- **Objetivo** + **artefato esperado** ("gere `backlog.md`", "revise a branch X").
- **Entradas**: URL/path, docs existentes, backlog, branch/PR.
- **Restrições**: stack, BC, "não altere código", "não commite".
- **Critério de parada**: "pare após gerar X e me mostre para aprovação".
- **Evidência**: peça `arquivo:linha`, IDs RF/RN, templates T01–T12.
- **Dúvida**: prefira que o agente pergunte a assumir.

> Depois de adicionar/editar agentes, **reinicie o opencode** (config não é hot-reloaded).

## Estrutura de Skills

### Orquestração Full-Stack

- `config-project-fullstack`: **ponto de entrada recomendado** — orquestra a criação de um projeto completo definindo qual agent chamar para backend + frontend + mobile + Docker/CI/CD, integrado com OpenSpec nos pontos de mudança

### Skills TypeScript (sem sufixo)

Principais skills disponíveis neste repositório:

- `config-project`: inicialização de monorepo com TurboRepo (web + backend) — inclui scaffold E2E (Supertest + Playwright)
- `config-new-module`, `config-shared-core`, `config-shared-web`, `config-shared-web-angular` e `config-shared-web-vue`: scaffolding de módulos/pacotes e **shell web admin** (Tailwind: sidebar, topbar, rodapé)
- `config-prisma`: setup inicial e padronização de Prisma no backend (script `.js`)
- `config-docker`: Dockerfile multi-stage NestJS + Next.js (node:20-alpine multi-stage)
- `config-cicd`: GitHub Actions — lint + test + build Docker + push GHCR + deploy
- `config-auth-core-basic`: auth core básico TypeScript (user, password, application)
- `config-auth-core-full`: auth core completo TypeScript (basic + role, permission, oauth)
- `config-auth-backend-basic`: auth backend NestJS (JWT, Passport, Prisma adapters)
- `config-auth-web-basic`: auth web Next.js (sign-in, sign-up, dashboard, users, profile)
- `core-entity`: modelagem de entidades de domínio
- `core-value-object`: criação de objetos de valor
- `core-domain-service`: regras de domínio transversais
- `core-use-case`: orquestração de regras de aplicação
- `core-dto`: contratos de entrada/saída e projeções
- `core-repository`: contratos e implementações de persistência
- `backend-prisma-data`: schema/migrações/adapters Prisma
- `core-query-cqrs`: consultas de leitura no padrão CQRS
- `backend-controller`: camada HTTP/NestJS
- `test-unit`: testes unitários domain+application (Jest, ≥95% coverage)
- `test-e2e`: testes E2E API (Supertest) e web (Playwright) — `create-e2e-spec.mjs` por BC
- `frontend-form-schema`: formulários React Hook Form + validação

### Skills Kotlin (sufixo `-kt`)

- `config-project-kt`: bootstrap projeto Kotlin multi-módulo com Gradle + Spring Boot
- `config-shared-core-kt`: kernel compartilhado de domínio (Entity, VO, Result, UseCase)
- `config-jpa-kt`: setup JPA/Spring Data, Flyway, Docker Compose (dev local)
- `config-docker-kt`: Dockerfile multi-stage Spring Boot (Gradle builder + JRE alpine runner)
- `config-cicd-kt`: GitHub Actions — gradle test + build Docker + push GHCR + deploy
- `config-new-module-kt`: criação de módulo Kotlin (package Gradle + módulo Spring Boot)
- `config-auth-core-basic-kt`: auth core básico Kotlin (user, password, application + testes)
- `config-auth-core-full-kt`: auth core completo Kotlin (basic + role, permission, oauth)
- `config-auth-backend-basic-kt`: auth backend Spring Boot (JWT, Security, JPA adapters, Flyway)
- `core-entity-kt`: entidades de domínio em Kotlin (data class, companion object, Result)
- `core-value-object-kt`: Value Objects em Kotlin (value class, data class)
- `core-domain-service-kt`: serviços de domínio puros em Kotlin
- `core-use-case-kt`: casos de uso em Kotlin (UseCase interface, suspend, Result)
- `core-dto-kt`: Data Transfer Objects em Kotlin (data class)
- `core-repository-kt`: contratos e implementações de repositório em Kotlin
- `core-query-cqrs-kt`: queries CQRS de leitura em Kotlin
- `backend-controller-kt`: controllers Spring Boot em Kotlin (@RestController)
- `backend-data-kt`: persistência JPA, Spring Data, migrations em Kotlin
- `test-unit-kt`: testes unitários domain+application (JUnit 5 + JaCoCo ≥95%)
- `test-e2e-kt`: testes E2E API Spring Boot (MockMvc + Postgres)

### Skills C# (sufixo `-cs`)

- `config-project-cs`: bootstrap projeto .NET com solução (.sln) multi-projeto Clean Architecture
- `config-shared-core-cs`: kernel compartilhado (Entity, ValueObject, Result, IUseCase, IRepository)
- `config-efcore-cs`: setup Entity Framework Core, DbContext, Fluent API, migrations
- `config-docker-cs`: Dockerfile multi-stage ASP.NET Core (SDK builder + aspnet runtime alpine)
- `config-cicd-cs`: GitHub Actions — dotnet test + build Docker + push GHCR + deploy
- `config-db-seed-cs`: seeding de dados com EF Core (DataSeeder, seeds por módulo)
- `config-new-module-cs`: criação de módulo .NET (Core + Infrastructure + Backend controller)
- `config-auth-core-basic-cs`: auth core básico C# (User, Password, Login/Register use cases)
- `config-auth-core-full-cs`: auth core completo C# (basic + Role, Permission, RBAC)
- `config-auth-backend-basic-cs`: auth backend ASP.NET Core (JWT, BCrypt, Register/Login/Me)
- `core-entity-cs`: entidades de domínio em C# (Entity base, Result, Equals/GetHashCode)
- `core-value-object-cs`: Value Objects em C# (record, ValueObject base)
- `core-domain-service-cs`: serviços de domínio puros em C#
- `core-use-case-cs`: casos de uso em C# (IUseCase, async, Result)
- `core-dto-cs`: Data Transfer Objects em C# (record)
- `core-repository-cs`: contratos de repositório em C# (IRepository, Result)
- `core-query-cqrs-cs`: queries CQRS de leitura em C#
- `backend-controller-cs`: controllers ASP.NET Core ([ApiController], ActionResult)
- `backend-data-cs`: persistência EF Core, adapters, configurations
- `test-unit-cs`: testes unitários Domain+Application (xUnit + Coverlet ≥95%)
- `test-e2e-cs`: testes E2E API (WebApplicationFactory + IntegrationTests)

### Skills Rust (sufixo `-rs`) — backend modular Axum

Layout obrigatório: `config-shared-core-rs/references/rust-namespace-layout.md` — camadas `domain` / `application` / `infrastructure` / `interfaces`, **sem** `domain::customer::Customer`.

**Bootstrap e infra:**
- `config-project-rs`: workspace Cargo (shared-kernel + api Axum), docker-compose dev
- `config-shared-core-rs`: kernel (Entity, ValueObject, DomainResult, UseCase)
- `config-new-module-rs`: scaffold BC em `crates/api/src/modules/<bc>/`
- `config-sqlx-rs`: migrations Postgres (sqlx)
- `config-docker-rs` / `config-cicd-rs`: produção e CI (clippy, test, coverage ≥95%, **memory leak check** ao fechar épico)

**Domínio e aplicação:**
- `core-entity-rs` / `core-value-object-rs` / `core-domain-service-rs` / `core-repository-rs` (ports)
- `core-dto-rs` / `core-use-case-rs` / `core-query-cqrs-rs`

**Infra e interface:**
- `backend-data-rs`: adapters sqlx (`*SqlxRepository`/`*RepositorySqlx`) + `CustomerRecord`
- `backend-controller-rs`: handlers Axum em `interfaces/http` (`mod.rs`/`routes.rs` + `handlers.rs`)
- `api-docs-rs`: OpenAPI/Swagger via utoipa (DTOs + handlers, `/docs`)
- `test-unit-rs` / `test-e2e-rs`: domain+app e integração HTTP

**Tutorial full-stack (Rust + Vue + Flutter):** [docs/tutorial/stacks/rust-vue-flutter.md](docs/tutorial/stacks/rust-vue-flutter.md)

**Tutorial full-stack (Rust + Leptos + Flutter):** [docs/tutorial/stacks/rust-leptos-flutter.md](docs/tutorial/stacks/rust-leptos-flutter.md)

### Skills Mobile Dioxus (sufixo `-dioxus-rs`) — Rust mobile (iOS + Android)

Skills para apps mobile **Dioxus 0.7** (`dx`) no mesmo workspace Cargo do backend Axum, com Clean Architecture por feature (`domain` / `application` / `infrastructure` / `presentation`) e `shared_kernel::DomainResult` compartilhado:

**Bootstrap e infra:**
- `config-mobile-dioxus-rs`: bootstrap do crate `mobile-dioxus` (Dioxus 0.7.10, features `default`/`desktop`/`mobile`, CLI `dx`) + layout de namespaces
- `config-dioxus-cicd-rs`: CI/CD mobile — gate de cobertura/fronteiras no PR e builds nativos Android/iOS opcionais (manual/tag, `dx`, sem assinatura no PR)

**Apresentação:**
- `core-dioxus-screen-rs`: telas com UI (component) separada da lógica (hook/use case), erros em lista completa
- `core-dioxus-widget-rs`: widgets reutilizáveis com Props tipadas
- `core-dioxus-navigation-rs`: dioxus-router com rotas tipadas, guards de auth e deep linking
- `core-dioxus-state-rs`: stores globais com `use_signal` + `use_context` e persistência local

**Domínio e integração:**
- `core-dioxus-native-access-rs`: abstração de APIs nativas (câmera, GPS, storage, notificações) via ports com mocks
- `backend-dioxus-api-client-rs`: cliente HTTP tipado (reqwest + rustls) com `Result<_, ApiError>` preservando `{ errors: [...] }`, retry GET 5xx/timeout e `204`/`401`

**Qualidade:**
- `test-dioxus-unit-rs`: testes unitários (domain+app ≥95%) e render tests com `dioxus-ssr` + `VirtualDom`
- `test-dioxus-e2e-rs`: E2E de contrato contra stub Axum em porta efêmera (sem Postgres/device)

**Orquestração full-stack:**
- `config-fullstack-rust-rs`: monorepo Axum + Leptos + Dioxus 0.7 com Shared Kernel e clientes HTTP tipados alinhados às rotas Axum

### Skills Java (sufixo `-java`) — backend Spring Boot

Layout obrigatório: `config-shared-core-java/references/java-namespace-layout.md` — domínio puro em `packages/<bc>/`, Spring em `apps/backend-java/modules/<bc>/`.

**Bootstrap e infra:**
- `config-project-java`: Gradle multi-module (shared + backend-java), docker-compose dev
- `config-shared-core-java`: kernel (Result, Entity, UseCase)
- `config-new-module-java`: scaffold BC em `packages/<bc>/` + módulo Spring
- `config-jpa-java`: migrations Flyway + JPA
- `config-docker-java` / `config-cicd-java`: produção e CI (JaCoCo ≥95%)

**Domínio e aplicação:**
- `core-entity-java` / `core-value-object-java` / `core-domain-service-java` / `core-repository-java`
- `core-dto-java` / `core-use-case-java` / `core-query-cqrs-java`

**Infra e interface:**
- `backend-data-java`: adapters JPA + `*JpaEntity` separado do domínio
- `backend-controller-java`: `@RestController` Spring
- `test-unit-java` / `test-e2e-java`: JUnit 5 + MockMvc

**Tutorial full-stack (Java + Vue + Flutter):** [docs/tutorial/stacks/java-vue-flutter.md](docs/tutorial/stacks/java-vue-flutter.md)

### Skills Frontend Angular (sufixo `-angular`) — Clean Architecture completa

Skills para projetos Angular 17+ standalone + NestJS com **todas as camadas DDD**:

**Domínio e Aplicação:**
- `frontend-entity-angular`: entidade TypeScript puro com `Result<T, E>`, `ok()`/`err()` e factory `create()` — sem dependências Angular
- `frontend-usecase-angular`: Angular service (`@Injectable`) como caso de uso — `Promise<Result<T>>`, injeta `InjectionToken<IRepository>`
- `frontend-repository-angular`: `HttpRepository implements IRepository` com HttpClient, DTO mapping, `try/catch → err()`

**Apresentação:**
- `config-project-angular`: bootstrap monorepo NestJS + Angular 17+ com **Tailwind CSS**, PrimeNG (widgets), proxy e docker-compose
- `config-shared-web-angular`: shell admin Tailwind (sidebar colapsável, topbar, rodapé, dashboard vazio)
- `frontend-page-angular`: listagem com DataTable PrimeNG, injeta UseCase (não Service HTTP direto)
- `frontend-form-angular`: formulário Reactive Forms, injeta UseCase, exibe `result.error` da camada de negócio

### Skills Frontend Leptos (sufixo `-leptos`) — Clean Architecture completa

Skills para Leptos SSR + Axum (workspace Cargo) com **todas as camadas DDD** — domínio Rust puro reutilizando `shared_kernel::DomainResult`:

**Domínio e Aplicação:**
- `frontend-entity-leptos`: entidade Rust puro com `shared_kernel::DomainResult<T>` e factory `try_new()` — sem dependências Leptos
- `frontend-usecase-leptos`: struct + `execute()` async retornando `DomainResult<T>` — injeta `Arc<dyn Repository>`
- `frontend-repository-leptos`: `HttpRepository` com reqwest, DTO serde, mapeamento para entidade

**Apresentação:**
- `config-project-leptos`: bootstrap crate `web-leptos` com cargo-leptos, Tailwind v4, API em `:4000`
- `config-shared-web-leptos`: shell admin Tailwind (sidebar colapsável, topbar, rodapé, dashboard vazio)
- `frontend-page-leptos`: listagem SSR com `Resource` + UseCase, erros completos na UI
- `frontend-form-leptos`: formulário com signals, submit via UseCase, exibe `Err(DomainErrors)` completo

### Skills Frontend Vue (sufixo `-vue`) — Clean Architecture completa

Skills para Vue 3 + **Tailwind CSS** + PrimeVue + NestJS com **todas as camadas DDD**:

**Domínio e Aplicação:**
- `frontend-entity-vue`: entidade TypeScript puro com `Result<T, E>` e factory `create()`
- `frontend-usecase-vue`: classes TypeScript puras (UseCase) com `Promise<Result<T>>` — instanciadas pela Pinia store
- `frontend-repository-vue`: `HttpRepository implements IRepository` com fetch, DTO mapping; Pinia store instancia `UseCase(repository)`

**Apresentação:**
- `config-project-vue`: bootstrap monorepo NestJS + Vue 3 + **Tailwind CSS** + PrimeVue (widgets), Pinia, proxy Vite
- `config-shared-web-vue`: shell admin Tailwind (sidebar colapsável, topbar, rodapé, dashboard vazio)
- `frontend-page-vue`: listagem DataTable PrimeVue, store usa UseCase (não fetch direto)
- `frontend-form-vue`: formulário vee-validate + Zod, `store.create()` retorna `Result` para exibir erros de negócio

### Skills Mobile Flutter (sufixo `-flutter`) — Clean Architecture completa

Skills para Flutter com **domain → data → presentation** e padrão `sealed class Result<T>`:

**Domínio e Aplicação:**
- `mobile-entity-flutter`: entidade Dart puro com `sealed class Result<T>` (Success/Failure), `sealed class <Bc>Failure`
- `mobile-usecase-flutter`: `abstract class UseCase<Type, Params>` com `Future<Result<Type>>` — sem Flutter deps
- `mobile-repository-flutter`: `IRepository` (Dart puro) + `RepositoryImpl` com Dio/datasource + `DioException → Failure`

**Apresentação:**
- `config-project-flutter`: bootstrap Flutter com clean architecture, Riverpod, Dio, go_router
- `mobile-screen-flutter`: tela com AsyncNotifier que injeta UseCase (não repository diretamente)
- `mobile-form-flutter`: formulário Flutter que chama UseCase via notifier, trata `result.when(success:, failure:)`

### Skills Mobile Android (sufixo `-android`) — Clean Architecture completa

Skills para Android Kotlin com Jetpack Compose e **domain → data → presentation** com `kotlin.Result<T>`:

**Domínio e Aplicação:**
- `mobile-entity-android`: entidade Kotlin puro com `sealed class Failure : Exception()` e `companion fun create(): Result<Entity>`
- `mobile-usecase-android`: `interface UseCase<in Params, out R>` com `suspend invoke(): Result<R>` — sem Android deps
- `mobile-repository-android`: `IRepository` Kotlin puro + `RepositoryImpl @Inject` com `runCatching {}` + Retrofit

**Apresentação:**
- `config-project-android`: bootstrap Android com Compose, Hilt, Retrofit e Navigation Compose
- `mobile-screen-android`: ViewModel `@Inject` recebe UseCase (não IRepository), expõe `StateFlow<UiState>`
- `mobile-form-android`: formulário Compose, ViewModel com `createState: StateFlow<CreateState>` + `LaunchedEffect`

### Skills de Requisitos, Migração e Planejamento (agnóstico de linguagem)

Skills para análise de sistemas existentes, modelagem DDD, estratégia de migração e planejamento ágil:

- `req-discovery`: analisar sistema existente (**qualquer linguagem** — PHP, Go, Python, Java, etc.) via URL ou caminho local, documentando requisitos em DDD/Clean Architecture
- `req-ddd-modeling`: aplicar o **Roadmap DDD** (Estratégico → Tático → Operacional) sobre requisitos — subdomínios (Core/Supporting/Generic), bounded contexts com cardinalidade (1:1, 1:N, N:1), context map, linguagem ubíqua, padrões táticos (entities, VOs, domain events) e recomendação de topologia (monólito modular vs microserviços)
- `req-migration-strategy`: definir a **estratégia de migração de legado** para DDD/Clean Architecture — Strangler Fig, sequência por BC, Anti-Corruption Layer (ACL) e plano de coexistência
- `req-agile-planning`: organizar requisitos em épicos, stories e tasks DDD, com referência aos **skills TS/KT/CS deste repositório** para implementação

### Skills de Modernização Protheus/ADVPL/TLPP

Skills para modernizar ambiente **Totvs Protheus** com DDD e arquitetura limpa, sem parar a operação:

- `req-protheus-discovery`: inventário de fontes ADVPL/TLPP, dicionário (SX2/SX3/SIX/SX7), pontos de entrada, jobs e integrações, com regras implícitas traduzidas para DDD
- `req-protheus-migration-strategy`: estratégia Strangler Fig — o que fica no ERP, o que vira API TLPP, o que vira microsserviço, cutover e rollback
- `backend-protheus-api-tlpp`: API REST em TLPP com contrato OpenAPI, segurança, idempotência e respeito às transações do ERP
- `core-protheus-anticorruption`: camada anticorrupção entre domínio moderno e tabelas do ERP, com value objects fiscais
- `test-protheus-contract`: testes de contrato e homologação da fronteira com o ERP (rejeição fiscal, crédito, estoque, idempotência)
- Agente `protheus-modernization-lead` (`.opencode/agent/`): orquestra discovery → estratégia → modelagem → implementação → testes

Regra do conjunto: análise antes de código e nunca inventar valor fiscal (NCM, CFOP, CSOSN, TES, alíquota).

### Skills de Análise (`analyse/`)

Camada de análise especialista com 12 skills agnósticas de linguagem — elicitação, stakeholders, legado, domínio, arquitetura, RNF, migração, priorização, stories, impacto, rastreabilidade e gate de qualidade. Levantamento completo, papel de cada skill e encaixe no fluxo em [`analyse/README.md`](analyse/README.md).

### Skills utilitárias (OpenSpec)

Também existem skills utilitárias para fluxo OpenSpec:

- `openspec-propose`
- `openspec-explore`
- `openspec-apply-change`
- `openspec-sync-specs`
- `openspec-sync-issues` — espelha changes/tasks para **Jira** e/ou **GitHub Issues** (MCP ou `gh`/API), com `.md` canônico
- `openspec-validate-dependencies` — valida o formato de tasks (`layer`/`vertical`) e o grafo de bloqueios
- `openspec-archive-change` — arquiva com gate de DoD do projeto e fechamento do tracker
- `openspec-context-cache` — cache de contexto por change

> Os comandos `commands/opsx-*` são **atalhos** que carregam a skill canônica (sem duplicar lógica); presets de projeto (ex.: `presets/pos/*`, `presets/fritta/*`) exemplificam especializações reais.

### Skills de workflow (Git)

- `git-organized-commits`: commits **atômicos por área** (sem `git add .`), mensagens convencionais com corpo descritivo e template de PR em 4 crases — agent **`Organized Git Commits`**

### Skills de contexto de agente (AGENTS.md)

- `config-agents-md`: gera e mantém **AGENTS.md** na raiz do projeto e em cada submódulo/subapp (monorepo, submodules Git, microserviços ou camadas). Faz descoberta da topologia, detecta stack e comandos reais de build/test/run por módulo, e monta um AGENTS.md raiz (mapa + convenções + fluxo) e um AGENTS.md por módulo (papel, stack, layout, comandos, skills aplicáveis). Idempotente via marcadores `BEGIN/END:agents-md generated`.

## Como usar como submódulo

Você pode instalar este repositório em `.agents` ou `.cloud`, conforme o runtime/agente utilizado no projeto.

### Opção A: pasta `.agents`

```bash
git submodule add <URL-DESTE-REPOSITORIO> .agents/skills
git submodule update --init --recursive
```

### Opção B: pasta `.cloud`

```bash
git submodule add <URL-DESTE-REPOSITORIO> .cloud/skills
git submodule update --init --recursive
```

### Opção C: pasta `.opencode` (opencode)

```bash
git submodule add <URL-DESTE-REPOSITORIO> .opencode/skills
git submodule update --init --recursive
```

## Atualizar skills no projeto consumidor

Para atualizar o ponteiro do submódulo para a versão mais recente:

```bash
# Exemplo com .agents
cd .agents/skills
git checkout main
git pull origin main
cd -

git add .agents/skills
git commit -m "chore(skills): atualiza submódulo skills-ddd-clean"
```

> Se o submódulo estiver em `.cloud`, ajuste o caminho nos comandos.

## Como contribuir com novas skills (a partir de outro projeto)

É possível evoluir as skills diretamente do repositório consumidor (onde o submódulo está instalado):

1. Entrar na pasta do submódulo.
2. Criar uma branch no repositório de skills.
3. Implementar/ajustar as skills.
4. Commitar e enviar para o remoto do repositório de skills.
5. Abrir PR e fazer merge.
6. Voltar ao projeto consumidor e atualizar o ponteiro do submódulo.

Exemplo:

```bash
cd .agents/skills
git checkout -b feat/nova-skill-ou-ajuste
# editar arquivos...
git add .
git commit -m "feat(skill): adiciona nova skill"
git push -u origin feat/nova-skill-ou-ajuste

# depois do merge no repo de skills
cd .agents/skills
git checkout main
git pull origin main
cd -
git add .agents/skills
git commit -m "chore(skills): aponta para nova versão"
```

## Configuração de namespace e padrões

O repositório versiona **apenas o exemplo**:

- `.env/skills.config.example.json`

O `skills.config.json` (e o override `skills.config.local.json`) é **do projeto consumidor**: copie o exemplo, ajuste os valores do seu projeto e **não versione** esse arquivo no repositório de skills (ele é ignorado pelo `.gitignore`). Precedência de resolução: flags de CLI > variáveis de ambiente > `skills.config.local.json` > `skills.config.json` > fallback do template.

Parâmetros principais disponíveis hoje:

- `namespace`: namespace dos packages (ex.: `@my-org`)
- `sharedModulePath`: caminho relativo completo do módulo shared (ex.: `packages/shared`, `packages/core/shared`)
- `frontendAppPath`: caminho relativo completo da app frontend (ex.: `apps/web`, `applications/front`)
- `backendAppPath`: caminho relativo completo da app backend (ex.: `apps/backend`, `services/api`)
- `frontendPort`: porta padrão da app frontend
- `backendPort`: porta padrão da app backend
- `frontendApiUrlEnvVar`: nome da env var de URL de API no frontend
- `backendPortEnvVar`: nome da env var de porta no backend
- `docsPath`: caminho relativo para documentação gerada (ex.: `docs`), usado por `req-discovery` e `req-agile-planning`

Convenção global de nomenclatura e padrões gerais:

- `skills-standards.md` (na raiz do repositório, ou `.agents/skills/skills-standards.md` quando usado como submódulo)

## Benefícios esperados

- consistência arquitetural entre projetos;
- menor tempo de setup e implementação;
- redução de divergências de naming e organização;
- evolução centralizada das práticas de DDD + Clean Architecture.

## 📄 Licença

Este projeto está licenciado sob a [MIT License](LICENSE). Sinta-se livre para usar, modificar e distribuir.
