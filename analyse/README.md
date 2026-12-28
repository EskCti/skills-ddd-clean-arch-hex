# Skills de Análise (`analyse/`)

Camada de **análise especialista** do repositório: 12 skills agnósticas de linguagem que alimentam o fluxo `req-*` (descoberta → modelagem DDD → planejamento) e o agente `analysis-specialist`. Nenhuma delas altera código — produzem artefatos de análise para decisão.

## Levantamento das skills

| Skill | Papel | Quando usar |
| --- | --- | --- |
| `requirements-elicitation` | Elicita requisitos com stakeholders: entrevistas, workshops, anotações → requisitos estruturados | Início de projeto novo ou modernização |
| `stakeholder-analysis` | Mapa poder × interesse, conflitos e estratégia de comunicação | Início de projeto, planejar engajamento |
| `legacy-code-analyzer` | Extrai requisitos implícitos, entidades, regras, fluxos e acoplamentos de código legado | Mapear legado antes de modernizar |
| `domain-model-extractor` | Extrai Bounded Contexts, entidades, VOs, agregados e Linguagem Ubíqua do legado | Antes de modelar DDD sobre sistema existente |
| `architecture-assessment` | Avalia arquitetura existente/proposta contra Clean/Hexagonal/DDD (acoplamento, coesão, violações) | Diagnóstico pré-modernização ou revisão greenfield |
| `nfr-specialist` | Requisitos não funcionais com métricas mensuráveis (desempenho, segurança, escala, privacidade) | Levantamento e decisões de arquitetura |
| `migration-strategy-advisor` | Estratégias de migração (Strangler Fig, ACL, Branch by Abstraction), riscos e dependências | Planejar modernização de legado |
| `prioritization-agent` | Priorização MoSCoW e Valor × Esforço × Risco × Urgência, quick wins e ROI | Roadmap de backlog/modernização |
| `user-story-generator` | Requisitos → User Stories com aceite Given/When/Then e dependências | Transformar especificação em backlog ágil |
| `change-impact-analyzer` | Impacto de mudanças em requisitos, sistemas, testes e prazos; custo de oportunidade | Antes de aceitar mudança de escopo |
| `traceability-matrix-builder` | Matriz objetivo → requisito → funcionalidade → teste; requisitos órfãos | Auditoria de completude pré-entrega |
| `validation-quality-gate` | Checklist de qualidade: ambiguidade, inconsistência, lacunas, testabilidade | Gate antes de aprovar requisito/spec |

## Como se encaixam no fluxo

1. **Descoberta:** `requirements-elicitation` + `stakeholder-analysis` (produto novo) ou `legacy-code-analyzer` + `domain-model-extractor` (legado).
2. **Avaliação:** `architecture-assessment` + `nfr-specialist`.
3. **Estratégia e prioridade:** `migration-strategy-advisor` + `prioritization-agent`.
4. **Backlog:** `user-story-generator` alimenta `req-agile-planning`.
5. **Governança contínua:** `change-impact-analyzer`, `traceability-matrix-builder` e `validation-quality-gate` em cada mudança/entrega.

Para legado **Totvs Protheus**, combine com as skills `req-protheus-discovery` e `req-protheus-migration-strategy` da raiz do repositório.

## Convenções

- Todas seguem o padrão do repositório: frontmatter com `name` (= pasta), `stack: agnostic` e `description` com gatilho de uso.
- Análise antes de código: a saída destas skills é entrada dos `req-*`, nunca implementação direta.
- Dúvida vira pergunta registrada, não suposição.
