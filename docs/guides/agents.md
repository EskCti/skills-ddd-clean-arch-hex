# Agentes prontos (opencode)

Guia dos **agentes de papel** que orquestram as skills deste repositório. A regra é simples: **skill = conhecimento**, **agent = papel + fluxo + permissões**. O agente não copia a skill; ele a invoca.

## Por que agentes de papel (e não um por skill)

Criar um agente para cada uma das 179 skills geraria sobreposição, contexto fragmentado e manutenção duplicada. O padrão sustentável é **poucos agentes com responsabilidade única**, cada um cobrindo uma fase:

| Agente | Modo | Foco | Pode editar |
|--------|------|------|-------------|
| `ddd-lead` | primary | Orquestra análise → modelagem → planejamento → implementação → qualidade | código e docs (com pedido) |
| `analysis-specialist` | subagent | Requisitos, stakeholders, NFR, legado ou greenfield (T01–T11) | **somente `docs/`** |
| `domain-architect` | subagent | DDD estratégico/tático, arquitetura, migração, topologia | **somente `docs/`** |
| `delivery-planner` | subagent | Stories, priorização, rastreabilidade, DoR, backlog | **`docs/` e `openspec/`** |
| `ddd-implementer` | subagent | Implementação inside-out por stack + testes | código |
| `quality-reviewer` | subagent | Gate de qualidade, coverage, E2E, CI, review | **read-only** |

> Regra de ouro: **análise/planejamento não escrevem código; implementação não inventa arquitetura; revisão não altera arquivos.**

## Fluxo

```
ddd-lead
  ├─ analysis-specialist   → docs/discovery + T01–T11
  ├─ domain-architect      → docs/modeling + ADRs
  ├─ delivery-planner      → docs/planning/backlog.md + DoR
  ├─ ddd-implementer       → código + testes (por BC, inside-out)
  └─ quality-reviewer      → veredito + DoD (sem editar)
```

O `ddd-lead` delega via ferramenta `task` e **para em cada gate** para aprovação. Você também pode acionar um subagente diretamente (`@analysis-specialist`, `@domain-architect`, etc.).

## Como usar neste repositório

1. Este repositório já traz `.opencode/agent/*.md` e um `opencode.json` com `skills.paths` apontando para a raiz.
2. **Reinicie o opencode** (config não é hot-reloaded).
3. Selecione o agente `ddd-lead` (ou chame um subagente com `@`).

## Como usar em outro projeto (consumidor)

As skills e os agentes podem ser copiados para o projeto consumidor:

```bash
# a partir da raiz deste repositório
node scripts/install-agents.mjs --target=../meu-projeto

# sobrescrever agentes existentes
node scripts/install-agents.mjs --target=../meu-projeto --force
```

O script copia `.opencode/agent/*.md` para `<target>/.opencode/agent/`. Depois:

1. Garanta que as skills estão disponíveis — instale este repositório como `.opencode/skills` ou configure `skills.paths` no `opencode.json` do consumidor.
2. Reinicie o opencode.
3. Use `ddd-lead` como agente principal ou acione os subagentes.

> Se o consumidor usa Cursor/Codex, os `agents/openai.yaml` de cada skill continuam válidos; os agentes de papel são o equivalente para opencode.

## Contrato de cada agente

- **Entrada**: objetivo, paths/URLs, restrições e artefatos esperados.
- **Saída**: artefatos + resumo + dúvidas/riscos + gate (pronto/não pronto).
- **Limites**: agentes de análise/planejamento só escrevem `docs/` (e `openspec/` no planner); `quality-reviewer` é read-only; `ddd-implementer` edita código mas não decide arquitetura.
- **Contexto**: todos leem `AGENTS.md`, `skills-standards.md` e os documentos donos do projeto.

## Relação com as skills

- Análise: `analyse/*`, `req-discovery`, `req-ddd-modeling`.
- Planejamento: `req-agile-planning`, `user-story-generator`, `prioritization-agent`, `traceability-matrix-builder`, `validation-quality-gate`.
- Implementação: `config-*`, `core-*`, `backend-*`, `frontend-*`, `mobile-*`, `core-dioxus-*`, `api-docs-rs`.
- Qualidade: `test-*`, `config-cicd-*`, `git-organized-commits`.

Referências: [fluxo requisito → dev](./workflow-req-to-dev.md) · [análise especialista](./analysis-expert-flow.md) · [convenções](../../skills-standards.md).
