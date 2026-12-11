use crate::{DomainError, DomainErrors};

/// Resultado de domínio: mantém a lista completa de erros (§5.1) sem
/// sombrear `std::result::Result`.
pub type DomainResult<T> = std::result::Result<T, DomainErrors>;

/// Acesso à lista de erros sem pattern matching em todo call site.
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

pub fn combine_errors(results: &[DomainResult<()>]) -> DomainErrors {
    let mut errors = DomainErrors::new();
    for result in results {
        if let Err(found) = result {
            errors.extend(found.clone());
        }
    }
    errors
}

pub fn combine2<T1, T2>(r1: DomainResult<T1>, r2: DomainResult<T2>) -> DomainResult<(T1, T2)> {
    match (r1, r2) {
        (Ok(v1), Ok(v2)) => Ok((v1, v2)),
        (Err(mut e1), Err(e2)) => {
            e1.extend(e2);
            Err(e1)
        }
        (Err(e1), Ok(_)) => Err(e1),
        (Ok(_), Err(e2)) => Err(e2),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combine2_aggregates_errors() {
        let r1: DomainResult<()> = Err(DomainErrors::single("e1"));
        let r2: DomainResult<()> = Err(DomainErrors::single("e2"));
        let combined = combine2(r1, r2);
        assert_eq!(combined.errors().len(), 2);
    }

    #[test]
    fn combine_errors_aggregates() {
        let r1: DomainResult<()> = Err(DomainErrors::single("e1"));
        let r2: DomainResult<()> = Ok(());
        assert_eq!(combine_errors(&[r1, r2]).into_inner().len(), 1);
    }
}
