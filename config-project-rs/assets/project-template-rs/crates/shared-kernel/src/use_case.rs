use async_trait::async_trait;

use crate::DomainResult;

#[async_trait]
pub trait UseCase<I, O> {
    async fn execute(&self, input: I) -> DomainResult<O>;
}
