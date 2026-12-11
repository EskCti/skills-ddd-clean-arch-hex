# Shared Kernel — padrões Rust

## Result (idiomático)

**Não redefina `Result`** — um `pub enum Result<T>` sombreia `std::result::Result` e atrapalha o operador `?` com `sqlx`, `axum` e demais crates. Use um **alias** para o `Result` da std com uma coleção de erros de domínio:

```rust
pub type DomainResult<T> = std::result::Result<T, DomainErrors>;
```

Failures sempre carregam **`DomainErrors`** (lista não vazia). Success é `Ok(T)`, sem lista de erros.

## DomainErrors (`error.rs`)

```rust
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DomainErrors(pub Vec<DomainError>);

impl DomainErrors {
    pub fn new() -> Self { Self(Vec::new()) }
    pub fn single(message: impl Into<String>) -> Self { Self(vec![DomainError::new(message)]) }
    pub fn add(&mut self, error: DomainError) { self.0.push(error); }
    pub fn extend(&mut self, other: DomainErrors) { self.0.extend(other.0); }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn as_slice(&self) -> &[DomainError] { self.0.as_slice() }
    pub fn into_inner(self) -> Vec<DomainError> { self.0 }
}
```

## DomainResult (`result.rs`)

```rust
pub type DomainResult<T> = std::result::Result<T, DomainErrors>;

pub trait DomainResultExt<T> {
    fn errors(&self) -> &[DomainError];
}

impl<T> DomainResultExt<T> for DomainResult<T> {
    fn errors(&self) -> &[DomainError] {
        match self {
            Ok(_) => &[],
            Err(errors) => errors.as_slice(),
        }
    }
}

pub fn combine2<T1, T2>(r1: DomainResult<T1>, r2: DomainResult<T2>) -> DomainResult<(T1, T2)> {
    match (r1, r2) {
        (Ok(v1), Ok(v2)) => Ok((v1, v2)),
        (Err(mut e1), Err(e2)) => { e1.extend(e2); Err(e1) }
        (Err(e1), Ok(_)) => Err(e1),
        (Ok(_), Err(e2)) => Err(e2),
    }
}

pub fn combine_errors(results: &[DomainResult<()>]) -> DomainErrors {
    let mut errors = DomainErrors::new();
    for result in results {
        if let Err(found) = result {
            errors.extend(found.clone());
        }
    }
    errors
}
```

## Entity combine (example)

```rust
let name = CustomerName::try_new(raw_name)?;   // ? propaga DomainErrors
let email = Email::try_new(raw_email)?;
```

Prefira combinar para acumular **todos** os erros:

```rust
let name = CustomerName::try_new(raw_name);
let email = Email::try_new(raw_email);
let (name, email) = combine2(name, email)?;
```

Ou manualmente:

```rust
let mut errors = DomainErrors::new();
if let Err(e) = name { errors.extend(e); }
if let Err(e) = email { errors.extend(e); }
if !errors.is_empty() { return Err(errors); }
```

## DomainError

```rust
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0}")]
pub struct DomainError(pub String);

impl DomainError {
    pub fn new(message: impl Into<String>) -> Self { Self(message.into()) }
    pub fn message(&self) -> &str { &self.0 }
}
```

Import: `use shared_kernel::{DomainError, DomainErrors, DomainResult, DomainResultExt, Entity, ValueObject, UseCase};`
