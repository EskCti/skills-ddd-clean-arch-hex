---
name: req-protheus-discovery
stack: agnostic
description: Levantar inventário de um ambiente Totvs Protheus (fontes ADVPL/TLPP, dicionário de dados SX2/SX3/SIX/SX7, pontos de entrada, jobs e integrações) e documentar regras de negócio implícitas em DDD/Clean Architecture, preparando a modernização via Strangler Fig. Usar quando o pedido envolver análise de legado Protheus, modernização de ERP, exposição de API REST TLPP ou migração de módulo ADVPL para microsserviço.
---

# Protheus Discovery

Analisar um ambiente **Totvs Protheus** existente e extrair inventário técnico e regras de negócio documentados em **DDD e Clean Architecture**, prontos para `req-protheus-migration-strategy` e `req-ddd-modeling`.

**IMPORTANTE: Este skill é de análise, não de implementação.** Você pode ler fontes, dicionário e documentação, mas NÃO deve alterar código, dicionário, parâmetros ou dados do ambiente analisado.

**Regra fiscal:** nunca inventar NCM, CFOP, CSOSN, TES ou alíquota. Valor fiscal vem do dicionário, da parametrização da empresa ou do responsável fiscal — na dúvida, registrar como pergunta aberta.

---

## Entrada

O usuário deve fornecer **pelo menos uma** das fontes:

| Tipo | Exemplo | Método de análise |
| --- | --- | --- |
| **Fontes ADVPL/TLPP** | pasta `custom/` com `.prw`, `.tlpp`, `.prx` | Leitura de código, funções, pontos de entrada |
| **Dicionário de dados** | exportações SX2/SX3/SIX/SX7 (CSV/planilha) | Mapeamento de tabelas, campos, índices e gatilhos |
| **Documentação/processo** | manuais, fluxos, planilhas do cliente | Regras de negócio declaradas |
| **Acesso de leitura** | ambiente de homologação somente leitura | Conferência de menus, parâmetros (SX6) e rotinas |

Se o usuário não especificar, pergunte:

> "Qual ambiente Protheus você quer analisar? Me passe as fontes ADVPL/TLPP e, se tiver, a exportação do dicionário (SX2/SX3/SIX/SX7)."

---

## Workflow

### Fase 1 — Inventário técnico

1. **Módulos e rotinas** — listar módulos em uso (SIGAFAT, SIGAEST, SIGAFIN, SIGAFIS, SIGACOM etc.) e rotinas customizadas.
2. **Fontes customizadas** — para cada `.prw`/`.tlpp`: função principal, tipo (rotina, ponto de entrada, job, API, relatório), tabelas acessadas e dependências.
3. **Pontos de entrada** — mapear PE por rotina padrão, o que alteram e risco de quebra em atualização de release.
4. **Jobs e agendamentos** — Schedule, frequência, o que processam e impacto operacional.
5. **Integrações** — APIs REST/SOAP existentes, arquivos (EDI, remessa/retorno bancário), marketplaces, e-commerce, WMS, fiscal.
6. **Parâmetros críticos** — MV_* relevantes ao escopo, sem expor segredos.

### Fase 2 — Dicionário e dados

1. **Tabelas (SX2)** — entidade de negócio provável de cada tabela customizada (prefixo Z/Y) e tabelas padrão centrais do escopo (ex.: SA1 clientes, SB1 produtos, SC5/SC6 pedidos, SD1/SD2 notas, SE1/SE2 financeiro).
2. **Campos (SX3)** — campos customizados, obrigatoriedade, validação (X3_VALID), inicializadores e relação com regra de negócio.
3. **Índices (SIX) e gatilhos (SX7)** — chaves de acesso e efeitos colaterais automáticos.
4. **Filial/empresa** — modo de compartilhamento das tabelas e impacto em qualquer API futura.

### Fase 3 — Regras de negócio implícitas

Para cada processo do escopo (venda, estoque, fiscal, financeiro, compras):

1. Fluxo atual passo a passo, incluindo exceções.
2. Validações e bloqueios (crédito, estoque, fiscal) e onde vivem: fonte, gatilho, PE ou parâmetro.
3. Cálculos: preço, desconto, imposto, comissão — fórmula e fonte dos parâmetros.
4. Documentos gerados: pedido, NF-e, boleto, remessa — e suas regras de numeração/série.
5. Perguntas abertas: tudo que não foi possível confirmar vira pergunta, nunca suposição.

### Fase 4 — Tradução para DDD

| Conceito Protheus | Tradução DDD |
| --- | --- |
| Tabela padrão/customizada | Aggregate ou Entity (conforme consistência) |
| Campo com validação/domínio | Value Object |
| Gatilho SX7 / ponto de entrada | Domain Service ou Domain Event |
| Rotina de processo (ex.: faturamento) | Use Case |
| TES / regra fiscal | Policy (valor vindo da empresa, nunca inventado) |
| Job de integração | Adapter de saída (porta hexagonal) |
| API REST TLPP existente | Adapter de entrada (porta hexagonal) |

Agrupar em **Bounded Contexts** prováveis (ex.: Vendas, Estoque, Fiscal, Financeiro) e marcar fronteiras de consistência transacional que a modernização não pode quebrar.

---

## Saída

`docs/analysis/protheus-inventory.md` contendo:

1. Resumo do ambiente (release, módulos, escopo analisado e fontes usadas).
2. Inventário de fontes customizadas, pontos de entrada, jobs e integrações.
3. Mapa de tabelas/campos relevantes com tradução para DDD.
4. Processos e regras de negócio, com perguntas abertas destacadas.
5. Riscos: PE frágil, regra só no código, dependência de release, dado fiscal não confirmado.
6. Próximo passo recomendado: `req-protheus-migration-strategy`.

**Checklist antes de entregar:**
- [ ] Nenhum arquivo do ambiente foi alterado.
- [ ] Nenhum valor fiscal foi inventado; dúvidas viraram perguntas abertas.
- [ ] Segredos (senhas, tokens, strings de conexão) não aparecem no relatório.
- [ ] Cada regra citada aponta a fonte (arquivo, tabela/campo ou documento).

## Governança (padrão do repositório)

- Análise antes de código: a saída desta skill é artefato de decisão, não implementação.
- Dúvida vira **pergunta aberta registrada**, nunca suposição silenciosa.
- Nunca inventar valor fiscal (NCM, CFOP, CSOSN, TES, alíquota); em contexto Protheus, o valor vem da parametrização da empresa.
- Segredo (senha, token, string de conexão) nunca entra em artefato, log ou commit.
- Artefatos seguem o formato comum: registro de regras de negócio, dúvidas/pendências, rastreabilidade objetivo → requisito → teste e gate de qualidade antes da aprovação.
