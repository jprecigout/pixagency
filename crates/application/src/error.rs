//! Errors returned by the use cases.

use pixagency_domain::{DomainError, RepositoryError};
use thiserror::Error;

/// Failure of a use case.
#[derive(Debug, Error)]
pub enum ApplicationError {
    /// The request breaks a business rule.
    #[error(transparent)]
    Domain(#[from] DomainError),

    /// The storage behind the repository port failed.
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
