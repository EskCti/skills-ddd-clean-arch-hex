---
name: core-dto-rs
stack: rust
description: Criar DTOs de aplicação Rust (InDTO/OutDTO) com serde. Usar quando o pedido envolver contratos de API na camada application.
---

# Core DTO (Rust)

## Overview

DTOs em `modules::<bc>::application::dto.rs` ou arquivos dedicados — `CreateCustomerInDTO`, `CustomerOutDTO`. A convenção da casa neste workspace é sufixo `InDTO` / `OutDTO` (ex.: `LoginInDTO`, `ProjectOutDTO`) e `*Params` para query params (ex.: `ListShowcaseParams`); siga o `AGENTS.md` do crate se houver convenção específica.

## Guidelines

- Ler `references/dto-pattern-rs.md` antes de implementar.
- `Deserialize` para entrada HTTP; `Serialize` para resposta.
- Sem lógica de negócio; validação de formato leve OK, regras de domínio nos VOs.
- Mapper explícito para a entidade (`to_entity`) e para o DTO (`CustomerOutDTO::from`).
- Nomes com sufixo `InDTO` / `OutDTO` (`Input`/`Output` só se o projeto adotar explicitamente).

## Workflow

1. Definir campos do contrato HTTP.
2. Criar `dto.rs` com derives serde.
3. Implementar mappers (`to_entity` / `from`).
4. Usar no handler (`backend-controller-rs`) e nas queries (`core-query-cqrs-rs`).

## References

- `references/dto-pattern-rs.md` — exemplo completo com serde + mappers + regras NO FAZER

## Global Standards

- Consultar `../skills-standards.md` seção **Rust**.
