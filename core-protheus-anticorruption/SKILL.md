---
name: core-protheus-anticorruption
stack: agnostic
description: Criar camada anticorrupção (DDD) entre domínio moderno e modelo do Totvs Protheus — tradução de tabelas/campos do ERP, value objects fiscais, idempotência e consistência eventual. Usar quando microsserviço ou aplicação moderna integrar com Protheus sem contaminar o domínio com nomes de tabela/campo do ERP.
---

# Core Protheus Anticorruption Layer

Proteger o **domínio moderno** do modelo do **Protheus**: tabela e campo do ERP ficam na borda (adapter), nunca no núcleo.

**Pré-requisito:** inventário (`req-protheus-discovery`) e fronteiras definidas em `req-protheus-migration-strategy`.

**Regra fiscal:** nunca inventar NCM, CFOP, CSOSN, TES ou alíquota. Value object fiscal valida formato e consistência; o valor vem da empresa/ERP.

---

## Princípios

1. **Linguagem do domínio primeiro:** `Cliente`, `Pedido`, `NotaFiscal` — não `SA1`, `SC5`, `SD2` no núcleo.
2. **Tradução explícita na borda:** mapper/adapter converte código, filial, status e campos customizados (Z/Y) para conceitos do domínio, e vice-versa.
3. **Value objects fiscais:** NCM, CFOP, CSOSN, CNPJ/CPF e chave de NF-e como tipos com validação, não string solta.
4. **Idempotência:** toda escrita vinda de fora carrega chave; reprocessar não duplica.
5. **Consistência eventual assumida:** sincronização com reconciliação e relatório de divergência, não promessa de transação distribuída.
6. **Erro do ERP traduzido:** rejeição fiscal, bloqueio de crédito/estoque e validação de campo viram erro de domínio compreensível.

---

## Workflow

1. Listar tabelas/campos do escopo a partir do inventário, incluindo customizados.
2. Definir portas (interfaces) no domínio: o que o núcleo precisa saber/fazer, sem mencionar ERP.
3. Implementar adapter na stack escolhida (`-rs`, `-java`, `-cs`, `-kt`, TypeScript) consumindo API TLPP (`backend-protheus-api-tlpp`) ou integração aprovada.
4. Testes: tradução ida/volta, idempotência, erro fiscal, filial incorreta, reprocessamento.
5. Reconciliação: rotina de conferência entre domínio e ERP com divergências reportadas.

## Saída

Portas no domínio, adapter de integração, value objects fiscais e testes de tradução/idempotência.

**Checklist antes de entregar:**
- [ ] Nenhum nome de tabela/campo do ERP vazou para o domínio.
- [ ] Escrita idempotente e reprocessável.
- [ ] Erro do ERP chega ao usuário como erro de negócio, sem stack trace.
- [ ] Reconciliação prevista para divergência entre sistemas.

## Governança (padrão do repositório)

- Análise antes de código: a saída desta skill é artefato de decisão, não implementação.
- Dúvida vira **pergunta aberta registrada**, nunca suposição silenciosa.
- Nunca inventar valor fiscal (NCM, CFOP, CSOSN, TES, alíquota); em contexto Protheus, o valor vem da parametrização da empresa.
- Segredo (senha, token, string de conexão) nunca entra em artefato, log ou commit.
- Artefatos seguem o formato comum: registro de regras de negócio, dúvidas/pendências, rastreabilidade objetivo → requisito → teste e gate de qualidade antes da aprovação.
