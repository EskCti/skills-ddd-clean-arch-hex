---
name: backend-protheus-api-tlpp
stack: tlpp
description: Projetar e implementar API REST em TLPP sobre o Totvs Protheus — rotas, autenticação, paginação, erros, versionamento e exposição segura de tabelas/rotinas do ERP sem quebrar transação. Usar quando o pedido envolver criar endpoint TLPP, expor dado do Protheus para sistema externo ou padronizar integração REST com o ERP.
---

# Backend Protheus API TLPP

Expor capacidades do **Protheus** via **API REST em TLPP** com contrato claro, segurança e respeito às transações do ERP.

**Pré-requisito:** inventário (`req-protheus-discovery`) e estratégia (`req-protheus-migration-strategy`) aprovados. Sem backlog aprovado, não implementar.

**Regra fiscal:** nunca inventar NCM, CFOP, CSOSN, TES ou alíquota. Endpoint fiscal só expõe o que a parametrização da empresa já define.

---

## Padrões

### Contrato
- Rotas por recurso de negócio (`/api/v1/clientes`, `/api/v1/pedidos`), nunca nome de tabela crua na URL pública.
- Contrato OpenAPI versionado junto do código; mudança incompatível sobe a versão.
- Paginação, filtro e ordenação explícitos; listagem sem limite é proibida.

### Segurança
- Autenticação por token/usuário de integração dedicado, com menor privilégio.
- Nunca expor senha, token ou string de conexão em log ou resposta.
- Validar empresa/filial em toda requisição; dado de outra filial não vaza.

### Transação e consistência
- Escrita que envolve rotina padrão usa a rotina oficial (execauto/rotina automática) quando existir, respeitando validações e pontos de entrada — não gravar direto na tabela por atalho.
- Operação de escrita aceita chave de idempotência; repetição não duplica pedido/nota/baixa.
- Erro de negócio do ERP vira resposta estruturada (código, mensagem, campo), sem stack trace.

### Observabilidade
- Log por requisição com correlação, sem dado sensível.
- Healthcheck simples e métrica de erro por endpoint.

---

## Workflow

1. Confirmar no inventário: tabelas, rotinas, pontos de entrada e regras do recurso.
2. Desenhar contrato OpenAPI e revisar com o consumidor antes de codar.
3. Implementar leitura primeiro; escrita só com idempotência e teste de contrato (`test-protheus-contract`).
4. Homologar em ambiente de teste com dados representativos, incluindo rejeição fiscal e bloqueio de crédito/estoque.
5. Publicar com flag/rota controlada e rollback descrito.

## Saída

Código TLPP do endpoint, contrato OpenAPI, testes de contrato e nota de homologação. 

**Checklist antes de entregar:**
- [ ] Nenhuma gravação direta em tabela padrão sem justificativa aprovada.
- [ ] Idempotência testada em escrita.
- [ ] Empresa/filial validada; segredo fora de log/resposta.
- [ ] Contrato OpenAPI atualizado e versionado.

## Governança (padrão do repositório)

- Análise antes de código: a saída desta skill é artefato de decisão, não implementação.
- Dúvida vira **pergunta aberta registrada**, nunca suposição silenciosa.
- Nunca inventar valor fiscal (NCM, CFOP, CSOSN, TES, alíquota); em contexto Protheus, o valor vem da parametrização da empresa.
- Segredo (senha, token, string de conexão) nunca entra em artefato, log ou commit.
- Artefatos seguem o formato comum: registro de regras de negócio, dúvidas/pendências, rastreabilidade objetivo → requisito → teste e gate de qualidade antes da aprovação.
