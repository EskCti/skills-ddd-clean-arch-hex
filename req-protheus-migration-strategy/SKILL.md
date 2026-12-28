---
name: req-protheus-migration-strategy
stack: agnostic
description: Definir estratégia de modernização de ambiente Totvs Protheus a partir do inventário de req-protheus-discovery — Strangler Fig, o que fica no ERP, o que vira API REST TLPP, o que vira microsserviço externo, sequência de cutover e rollback. Usar quando o pedido envolver plano de migração/modernização Protheus, saída de módulo ADVPL ou coexistência ERP + sistema moderno.
---

# Protheus Migration Strategy

Transformar o inventário de `req-protheus-discovery` em **plano de modernização executável**, sem parar a operação da empresa.

**IMPORTANTE: Este skill é de planejamento, não de implementação.** Nenhum código, dicionário ou parâmetro do Protheus é alterado aqui.

**Regra fiscal:** nunca inventar NCM, CFOP, CSOSN, TES ou alíquota. Decisão fiscal depende da parametrização da empresa e do responsável fiscal.

---

## Entrada

- `docs/analysis/protheus-inventory.md` (saída de `req-protheus-discovery`).
- Restrições do cliente: janela de manutenção, release do Protheus, licenças, equipe ADVPL disponível.
- Stack alvo do sistema moderno (Rust/Java/C#/Kotlin/TypeScript), se já definida.

Sem inventário, volte para `req-protheus-discovery`. Não planeje migração sobre suposição.

---

## Workflow

### Fase 1 — Classificar cada capacidade

Para cada processo/rotina do inventário, decidir o destino:

| Destino | Quando |
| --- | --- |
| **Fica no Protheus** | Regra fiscal/contábil central, alto acoplamento, sem ganho claro de saída |
| **API REST TLPP** | Dado/processo do ERP precisa ser consumido fora, sem sair do ERP |
| **Microsserviço externo** | Experiência nova (portal, mobile, marketplace), escala ou ritmo de mudança diferente do ERP |
| **Aposentar** | Customização sem uso, relatório substituído, job morto |

### Fase 2 — Fronteiras e consistência

1. Bounded Contexts e dono de cada dado (quem é a fonte da verdade).
2. Transações que não podem quebrar (ex.: faturamento + estoque + financeiro) e como a coexistência as respeita.
3. Camada anticorrupção (`core-protheus-anticorruption`) em toda fronteira com tabela do ERP.
4. Idempotência e reprocessamento em integrações (pedido, NF-e, baixa financeira).

### Fase 3 — Sequência Strangler Fig

1. Ordenar por valor × risco: primeiro leitura (consulta), depois escrita reversível, por último processo crítico.
2. Feature flag por rota/processo, com rollback testado antes do cutover.
3. Coexistência: período, sincronização, conferência (reconciliação) e critério de desligamento do legado.
4. Janelas, responsáveis e comunicação com a operação.

### Fase 4 — Riscos e perguntas abertas

Pontos de entrada frágeis, dependência de release, regra só no código, dado fiscal não confirmado e licença/usuário de integração.

---

## Saída

`docs/analysis/migration-strategy.md` com: classificação por capacidade, fronteiras/consistência, sequência de cutover com rollback, riscos e perguntas abertas. Próximo passo: `req-agile-planning` para virar backlog.

**Checklist antes de entregar:**
- [ ] Toda capacidade do inventário tem destino decidido ou pergunta aberta.
- [ ] Nenhum valor fiscal foi inventado.
- [ ] Cada cutover tem rollback descrito e testável.
- [ ] Fonte da verdade de cada dado está explícita.

## Governança (padrão do repositório)

- Análise antes de código: a saída desta skill é artefato de decisão, não implementação.
- Dúvida vira **pergunta aberta registrada**, nunca suposição silenciosa.
- Nunca inventar valor fiscal (NCM, CFOP, CSOSN, TES, alíquota); em contexto Protheus, o valor vem da parametrização da empresa.
- Segredo (senha, token, string de conexão) nunca entra em artefato, log ou commit.
- Artefatos seguem o formato comum: registro de regras de negócio, dúvidas/pendências, rastreabilidade objetivo → requisito → teste e gate de qualidade antes da aprovação.
