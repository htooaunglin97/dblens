use async_trait::async_trait;
use pglens_domain::DomainError;

/// Read-only catalog access used by the explorer and the probe endpoint.
///
/// The PostgreSQL implementation lives in `pglens-postgres`. Other ports
/// (`QueryPort`, `SecretPort`, `StatePort`) follow the same pattern.
#[async_trait]
pub trait CatalogPort: Send + Sync {
    /// Returns the server version string, for example `PostgreSQL 18.0`.
    async fn server_version(&self) -> Result<String, DomainError>;
}
