use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0}")]
pub struct DomainError(pub String);

impl DomainError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }

    pub fn message(&self) -> &str {
        &self.0
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::new(message)
    }

    pub fn external(message: impl Into<String>) -> Self {
        Self::new(message)
    }
}

/// Coleção de erros de domínio acumulados (§5.1).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DomainErrors(pub Vec<DomainError>);

impl DomainErrors {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn single(message: impl Into<String>) -> Self {
        Self(vec![DomainError::new(message)])
    }

    pub fn add(&mut self, error: DomainError) {
        self.0.push(error);
    }

    pub fn extend(&mut self, other: DomainErrors) {
        self.0.extend(other.0);
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn as_slice(&self) -> &[DomainError] {
        self.0.as_slice()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, DomainError> {
        self.0.iter()
    }

    pub fn into_inner(self) -> Vec<DomainError> {
        self.0
    }
}

impl From<DomainError> for DomainErrors {
    fn from(error: DomainError) -> Self {
        Self(vec![error])
    }
}

impl From<Vec<DomainError>> for DomainErrors {
    fn from(errors: Vec<DomainError>) -> Self {
        Self(errors)
    }
}

impl IntoIterator for DomainErrors {
    type Item = DomainError;
    type IntoIter = std::vec::IntoIter<DomainError>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error("domain: {0}")]
    Domain(#[from] DomainError),
    #[error("not found")]
    NotFound,
    #[error("internal: {0}")]
    Internal(String),
}
