use async_trait::async_trait;
use pglens_domain::DomainError;

/// Read-only access to PostgreSQL catalog metadata.
///
/// Implemented by `pglens-postgres`. Future ports (`QueryPort`, `SecretPort`,
/// `StatePort`) follow the same pattern: an application-owned trait, a thin
/// infrastructure adapter, and a fake in tests.
#[async_trait]
pub trait CatalogPort: Send + Sync {
    /// Returns the server version string, e.g. `PostgreSQL 18.0`.
    async fn server_version(&self) -> Result<String, DomainError>;
}
