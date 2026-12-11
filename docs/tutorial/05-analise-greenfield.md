# Tutorial 05 — Análise de Produto Novo (Greenfield)

Agents: `Requirements Elicitation` → `Stakeholder Analysis` → `NFR Specialist` → `DDD Modeling` → `User Story Generator` → `Prioritization Agent` → `Traceability Matrix Builder` → `Validation & Quality Gate` → `Agile Planning` → `Change Impact Analyzer` (pós-baseline).

**Cenário**: **AgendaPro** — SaaS de agendamento para pequenos negócios (barbearias, clínicas, salões). Produto **novo**, sem código legado.

**Quando usar**: produto, módulo ou feature **sem sistema existente** para analisar. Se houver legado, use o [Tutorial 01](./01-pipeline-discovery-planning.md).

> **Diferença central**: `req-discovery` é para **sistemas existentes**. Em greenfield, a entrada é a **elicitação + descrição do produto**; o `req-ddd-modeling` e o `req-agile-planning` aceitam descrição livre/documento como fonte.

> **Templates**: os artefatos abaixo seguem a biblioteca **T01–T12** em [`references/templates-luiza-silva.md`](../../references/templates-luiza-silva.md). Os nomes de arquivo são sugestões; os artefatos **canônicos** do pipeline continuam sendo `requirements.md`, `ddd-strategic-model.md`, `ddd-tactical-model.md` e `backlog.md`.

---

## Visão do fluxo

```
IDEA/PRODUTO
   │
   ├─ requirements-elicitation + stakeholder-analysis   → entrevistas, personas, poder × interesse
   ├─ nfr-specialist                                     → RNFs mensuráveis
   ├─ req-ddd-modeling                                   → subdomínios, BCs, entidades, VOs, context map
   ├─ user-story-generator                               → stories + Given/When/Then
   ├─ prioritization-agent                               → MoSCoW + roadmap
   ├─ traceability-matrix-builder                        → objetivo → requisito → story → teste
   ├─ validation-quality-gate                            → DoR (T11)
   ├─ req-agile-planning                                 → backlog.md (EP-000 + BCs)
   └─ change-impact-analyzer                             → mudanças pós-baseline (T08/T09)
```

---

## Etapa 0 — Enquadramento do produto

Antes de pedir requisitos, deixe explícito **problema, público e escopo do MVP**.

**Agent:** `Requirements Elicitation` (ou o próprio agente principal)

> Vamos criar o **AgendaPro**, um SaaS para pequenos negócios gerenciarem serviços, profissionais e agendamentos. Público: barbearias, clínicas e salões. MVP: cadastro de serviços/profissionais, agenda, agendamento pelo cliente e notificações. Fora do MVP: pagamento online e marketplace. Gere um `product-brief.md` com objetivo, personas, escopo e critérios de sucesso.

Saída sugerida: `docs/discovery/agendapro/product-brief.md`.

---

## Etapa 1 — Stakeholders e elicitação

**Agents:** `Stakeholder Analysis` + `Requirements Elicitation`

> Mapeie os stakeholders do AgendaPro (poder × interesse), conflitos e plano de comunicação. Depois gere roteiros de entrevista por persona (dono do negócio, profissional, cliente final, financeiro, suporte, compliance/LGPD) usando o template T01.

Exemplo de saída (stakeholders):

| Stakeholder | Poder | Interesse | Quadrante | Valida o quê |
|-------------|-------|-----------|-----------|--------------|
| Dono do negócio | Alto | Alto | Gerenciar de perto | Escopo, preço, relatórios |
| Profissional | Médio | Alto | Manter satisfeito | Agenda, bloqueios, notificações |
| Cliente final | Baixo | Alto | Manter informado | Fluxo de agendamento |
| Financeiro | Alto | Médio | Manter satisfeito | Cobrança, repasses, inadimplência |
| Compliance/LGPD | Alto | Médio | Manter satisfeito | Consentimento, retenção, exclusão |

Entrevistas (T01/T02) geram:

- `docs/discovery/agendapro/interview-notes.md` (T02);
- `docs/discovery/agendapro/questions.md` (T07 — dúvidas/pendências);
- `docs/discovery/agendapro/decisions.md` (T06 — decisões).

> Em greenfield, a elicitação **substitui** o `legacy-code-analyzer`: não há código para extrair requisitos; há pessoas e processos para descobrir.

---

## Etapa 2 — Requisitos, regras e RNFs

**Agents:** `Requirements Elicitation` + `NFR Specialist`

> Consolide as entrevistas em requisitos RF/RNF/RN (T03/T05) para o MVP do AgendaPro. Para cada RNF, defina métrica, alvo e forma de verificação.

Exemplo de requisitos:

| ID | Tipo | Descrição | Regra/Origem |
|----|------|-----------|--------------|
| RF-001 | Funcional | Dono cadastra serviços com duração e preço | Entrevista dono |
| RF-002 | Funcional | Cliente agenda horário disponível | Entrevista cliente |
| RF-003 | Funcional | Sistema envia confirmação e lembrete | Entrevista profissional |
| RN-001 | Regra | Agendamento exige antecedência mínima de 2h | Política do negócio |
| RN-002 | Regra | Cancelamento até 4h antes libera o horário; depois gera taxa | Política do negócio |
| RN-003 | Regra | Profissional não pode ter dois agendamentos sobrepostos | Invariante de agenda |

Exemplo de RNFs mensuráveis:

| ID | Categoria | Métrica | Alvo | Verificação |
|----|-----------|---------|------|-------------|
| RNF-001 | Performance | p95 da listagem de agenda | < 300 ms | teste de carga |
| RNF-002 | Disponibilidade | uptime mensal | ≥ 99,9% | monitoração/SLO |
| RNF-003 | Segurança | isolamento multi-tenant | 100% das queries filtradas por tenant | teste + revisão |
| RNF-004 | Privacidade | consentimento e exclusão (LGPD) | fluxo completo | teste E2E + auditoria |
| RNF-005 | Acessibilidade | WCAG 2.2 AA nas telas críticas | sem violações críticas | auditoria automatizada |

Saída: `docs/discovery/agendapro/requirements.md` + `nfr.md`.

---

## Etapa 3 — Modelagem DDD (a partir dos requisitos, não do código)

**Agent:** `DDD Modeling` (`req-ddd-modeling`)

> A partir de `docs/discovery/agendapro/{product-brief,requirements,nfr}.md`, produza o modelo estratégico e tático do AgendaPro: subdomínios, Bounded Contexts, context map, linguagem ubíqua, entidades, VOs, agregados e eventos.

Exemplo de saída (estratégico):

| Subdomínio | Tipo | Bounded Context | Cardinalidade |
|------------|------|-----------------|---------------|
| Agendamento | **Core** | Scheduling | 1:1 |
| Catálogo | Supporting | Catalog | 1:1 |
| Identidade/Acesso | Generic | Identity & Access | 1:1 |
| Notificações | Generic | Notifications | 1:N |
| Cobrança (futuro) | Supporting | Billing | 1:1 |

Exemplo (tático — BC Scheduling):

- **Aggregate root**: `Appointment`
- **Entities**: `Appointment`, `Professional`, `Service`
- **VOs**: `TimeSlot`, `Duration`, `Money`, `Email`, `Phone`
- **Domain events**: `AppointmentScheduled`, `AppointmentCancelled`, `AppointmentRescheduled`
- **Invariantes**: sem sobreposição de horário do profissional; antecedência mínima; duração compatível com o serviço.

> **Não use `domain-model-extractor` em greenfield** — ele extrai modelo de **código legado**. Aqui o modelo nasce dos requisitos via `req-ddd-modeling`.

Saída: `docs/modeling/agendapro/ddd-strategic-model.md` + `ddd-tactical-model.md`.

---

## Etapa 4 — Planejamento: stories, priorização, rastreabilidade e DoR

### 4.1 User Stories

**Agent:** `User Story Generator`

> Converta os requisitos do MVP em User Stories com Given/When/Then (T04), rastreáveis aos RFs.

Exemplo:

```markdown
### US-002 — Agendar horário
**Como** cliente do negócio, **quero** escolher um horário disponível, **para** confirmar meu atendimento.

**Rastreabilidade:** RF-002, RN-001, RN-003

**Critérios de aceite**
- Dado que existe horário livre para o serviço e profissional
- Quando o cliente confirma o agendamento
- Então o horário fica reservado e o cliente recebe confirmação

**Exceções**
- Horário já ocupado → 409 com lista de horários alternativos
- Antecedência < 2h → 422 com a regra violada
```

### 4.2 Priorização

**Agent:** `Prioritization Agent`

> Priorize as stories do MVP com MoSCoW, matriz Valor × Esforço × Risco × Urgência, quick wins e ROI.

Exemplo (MoSCoW): `US-002` (agendar) = **Must**; `US-003` (notificações) = **Should**; `US-005` (relatórios) = **Could**; `US-009` (marketplace) = **Won't (MVP)**.

### 4.3 Rastreabilidade

**Agent:** `Traceability Matrix Builder`

> Monte a matriz objetivo → requisito → story → teste e aponte órfãos.

| Objetivo | Requisito | Story | Teste |
|----------|-----------|-------|-------|
| Reduzir faltas | RF-003 | US-003 | E2E lembrete enviado |
| Agenda sem conflito | RF-002 / RN-003 | US-002 | unit `Appointment` + E2E conflito |
| Previsibilidade financeira | RN-002 | US-004 | unit cancelamento/taxa |

### 4.4 Gate de qualidade (DoR)

**Agent:** `Validation & Quality Gate`

> Aplique o checklist T11 em cada story; emita veredito (aprovado / com ressalvas / rejeitado) e liste correções.

Saída: `docs/planning/agendapro/{stories.md,prioritization.md,traceability.md,dor.md}`.

---

## Etapa 5 — Backlog e handoff para implementação

**Agent:** `Agile Planning` (`req-agile-planning`)

> A partir de `docs/modeling/agendapro/*` e do `delivery-profile.md` (backend + mobile, sem legacy), gere `backlog.md` com épicos = BCs, stories com critérios e tasks por camada com **Agent + Prompt**.
>
> Na **Fase 0** do skill, defina a matriz de entrega (backend Rust/Axum + mobile Dioxus) e gere o `delivery-profile.md` antes do backlog.

Exemplo de EP-000 + épico:

```markdown
## EP-000: [TECH] Bootstrap
- [ ] `infra:setup` → **Agent:** `Config Project (Rust)`
- [ ] `infra:cicd`  → **Agent:** `Config CI/CD (Rust)`
- [ ] `infra:context` → **Agent:** `Config AGENTS.md`

## EP-001: Scheduling (Core)
- [ ] `domain:vo`     → **Agent:** `Core Value Object (Rust)`
- [ ] `domain:entity` → **Agent:** `Core Entity (Rust)`
- [ ] `app:usecase`   → **Agent:** `Core Use Case (Rust)`
- [ ] `interface:controller` → **Agent:** `Backend Controller (Rust)`
- [ ] `test:unit`     → **Agent:** `Unit Tests (Rust)`
- [ ] `test:e2e`      → **Agent:** `E2E Tests (Rust)`
```

Depois do backlog, escolha a stack de implementação:

- Rust API + mobile Dioxus: [Microserviço Axum + Dioxus](./stacks/rust-axum-dioxus.md)
- Rust + Leptos + Flutter: [Rust + Leptos + Flutter](./stacks/rust-leptos-flutter.md)
- Outras combinações: [Hub Full-Stack](./02-fullstack-project-setup.md)

---

## Etapa 6 — Mudança pós-baseline (quando acontecer)

**Agent:** `Change Impact Analyzer`

> O dono do negócio pediu **pagamento antecipado** no agendamento. Registre a solicitação (T08), analise impacto (T09) em requisitos, stories, agenda, integrações, dados e prazo, e recomende aceitar/adiar/particionar.

Isso fecha o ciclo de **gestão de requisitos**: mudança registrada, impacto analisado, decisão rastreável (T06) e backlog atualizado.

---

## Quais skills de `analyse/*` usar em greenfield

| Skill | Greenfield | Observação |
|-------|------------|------------|
| `requirements-elicitation` | **Sempre** | Substitui a extração de código na descoberta. |
| `stakeholder-analysis` | **Sempre** | Define quem valida o quê. |
| `nfr-specialist` | **Sempre** | RNFs mensuráveis antes da arquitetura. |
| `user-story-generator` | **Planejamento** | Stories + GWT rastreáveis. |
| `prioritization-agent` | **Planejamento** | MoSCoW, quick wins, ROI. |
| `traceability-matrix-builder` | **Planejamento/auditoria** | Detecta órfãos. |
| `validation-quality-gate` | **Gate DoR** | Aprova/rejeita requisitos. |
| `change-impact-analyzer` | **Pós-baseline** | Mudanças de escopo. |
| `architecture-assessment` | **Opcional** | Revisão da arquitetura **proposta** (não só legado). |
| `domain-model-extractor` | **N/A** | É para legado; use `req-ddd-modeling`. |
| `legacy-code-analyzer` | **N/A** | Não há código legado. |
| `migration-strategy-advisor` | **N/A** | Não há migração. |

---

## Artefatos esperados

```
docs/
├── discovery/agendapro/
│   ├── product-brief.md
│   ├── stakeholders.md
│   ├── interview-notes.md
│   ├── questions.md
│   ├── decisions.md
│   ├── requirements.md
│   └── nfr.md
├── modeling/agendapro/
│   ├── ddd-strategic-model.md
│   └── ddd-tactical-model.md
└── planning/agendapro/
    ├── delivery-profile.md
    ├── stories.md
    ├── prioritization.md
    ├── traceability.md
    ├── dor.md
    └── backlog.md
```

---

## Prompt de kickoff (copiar/colar)

> Quero criar o **AgendaPro**, um SaaS de agendamento para pequenos negócios. É um **produto novo** (sem legado). Siga o fluxo greenfield do `docs/tutorial/05-analise-greenfield.md`:
> 1. `requirements-elicitation` + `stakeholder-analysis` (personas, entrevistas, T01/T02);
> 2. `nfr-specialist` (RNFs mensuráveis);
> 3. `req-ddd-modeling` a partir dos requisitos (BCs, entidades, VOs, context map);
> 4. `user-story-generator` + `prioritization-agent` + `traceability-matrix-builder` + `validation-quality-gate`;
> 5. `req-agile-planning` para gerar o `backlog.md` com Agent + Prompt por task.
> Não use `legacy-code-analyzer` nem `domain-model-extractor` (não há código legado).

---

## Checklist

- [ ] Product brief com problema, personas, escopo e critérios de sucesso.
- [ ] Stakeholders (poder × interesse) e plano de comunicação.
- [ ] Entrevistas (T01/T02) e dúvidas/pendências (T07) registradas.
- [ ] RF/RNF/RN com métricas mensuráveis (T03/T05).
- [ ] Modelo DDD estratégico + tático (BCs, entidades, VOs, context map).
- [ ] User Stories com Given/When/Then (T04) e rastreabilidade.
- [ ] Priorização MoSCoW + matriz de valor.
- [ ] Matriz de rastreabilidade e gate DoR (T11).
- [ ] `backlog.md` com EP-000 + tasks por camada (Agent + Prompt).
- [ ] Mudanças pós-baseline com T08/T09 quando ocorrerem.

---

## Próximos passos

- [Tutorial 01 — Legado](./01-pipeline-discovery-planning.md) (quando houver sistema existente).
- [Fluxo de análise especialista](../guides/analysis-expert-flow.md).
- [Templates T01–T12](../../references/templates-luiza-silva.md).
- [Microserviço Axum + Mobile Dioxus](./stacks/rust-axum-dioxus.md).
