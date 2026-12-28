---
name: test-protheus-contract
stack: agnostic
description: Testar contrato entre sistema moderno e API/integração do Totvs Protheus — mocks do ERP, cenários de rejeição fiscal, bloqueio de crédito/estoque, idempotência e checklist de homologação. Usar quando houver integração com Protheus para validar antes de produção.
---

# Test Protheus Contract

Garantir que a fronteira com o **Protheus** se comporta como o contrato promete, inclusive nos erros que o ERP devolve.

**Pré-requisito:** contrato OpenAPI (`backend-protheus-api-tlpp`) e camada anticorrupção (`core-protheus-anticorruption`) definidos.

**Regra fiscal:** cenário fiscal usa dado de homologação da empresa; nunca inventar NCM, CFOP, CSOSN, TES ou alíquota para fazer teste passar.

---

## Cenários obrigatórios

### Leitura
- Consulta existente, inexistente e de outra filial.
- Paginação, filtro e ordenação conforme contrato.
- Campo customizado (Z/Y) presente, vazio e com valor legado inesperado.

### Escrita
- Sucesso completo com conferência do registro gerado no ERP.
- Repetição com a mesma chave de idempotência não duplica.
- Validação de campo obrigatória e formato inválido.
- Bloqueio de crédito, estoque insuficiente e rejeição fiscal retornam erro de negócio estruturado.
- Timeout/indisponibilidade do ERP: retry seguro, sem duplicar e sem perder a solicitação.

### Contrato
- Resposta conforme OpenAPI (schema, tipos, códigos HTTP).
- Mudança de contrato quebra o teste antes de quebrar o consumidor.

---

## Workflow

1. Montar mock do ERP a partir do contrato para teste rápido no CI.
2. Rodar suíte contra ambiente de homologação do Protheus antes de qualquer cutover.
3. Registrar evidência: entrada, resposta do ERP e conferência do efeito (pedido/nota/baixa).
4. Checklist de homologação assinado com a operação: processo, exceção e rollback.

## Saída

Suíte de testes de contrato, evidências de homologação e checklist de cutover.

**Checklist antes de entregar:**
- [ ] Erro fiscal/crédito/estoque coberto, não só caminho feliz.
- [ ] Idempotência provada com repetição real.
- [ ] Mock e homologação concordam com o contrato.
- [ ] Rollback testado ou explicitamente pendente com responsável.

## Governança (padrão do repositório)

- Análise antes de código: a saída desta skill é artefato de decisão, não implementação.
- Dúvida vira **pergunta aberta registrada**, nunca suposição silenciosa.
- Nunca inventar valor fiscal (NCM, CFOP, CSOSN, TES, alíquota); em contexto Protheus, o valor vem da parametrização da empresa.
- Segredo (senha, token, string de conexão) nunca entra em artefato, log ou commit.
- Artefatos seguem o formato comum: registro de regras de negócio, dúvidas/pendências, rastreabilidade objetivo → requisito → teste e gate de qualidade antes da aprovação.
