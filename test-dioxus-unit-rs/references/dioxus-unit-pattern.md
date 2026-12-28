# Dioxus — Padrão de Testes Unitários e Render (Dioxus 0.7)

## Domínio/Aplicação (sem Dioxus)

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_rejects_invalid_and_accumulates_errors() {
        let result = Email::try_new("x@");
        assert!(matches!(result, Err(errors) if errors.len() >= 1));
    }
}
```

## Componente com `dioxus-ssr` + `VirtualDom`

Dev-dependency: `dioxus-ssr = "0.7"` (e `dioxus-history`/`dioxus-router` quando testar rotas/guards).

```rust
use dioxus::prelude::*;

#[test]
fn login_screen_shows_all_errors() {
    let errors = vec!["E-mail inválido".to_string(), "Senha curta".to_string()];
    let html = dioxus_ssr::render_element(rsx! {
        LoginView { errors: errors.clone(), loading: false, ..Default::default() }
    });
    for e in errors {
        assert!(html.contains(&e));
    }
}
```

Para componentes que usam hooks/contexto, use `VirtualDom`:

```rust
#[test]
fn nav_renders_items() {
    let mut vdom = VirtualDom::new(NavHarness);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("Portfólio"));
}
```

## Mocks de ports

- `mockall` para traits `#[async_trait]`; structs fake para casos simples.
- Nunca compilar device code nem usar runtime Dioxus em testes de domínio/aplicação.

## Cobertura

- Gate apenas domain+application:
  ```bash
  cargo llvm-cov -p mobile-dioxus --lib --summary-only --fail-under-lines 95 \
    --ignore-filename-regex '(infrastructure|presentation|services|navigation|widgets|shared|app\.rs|main\.rs)'
  ```
- Render tests em `tests/render_screens.rs` são de integração e ficam fora do cálculo de cobertura.
