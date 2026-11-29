//! PostgreSQL adapter.
//!
//! The Step 0 build uses a stub so the workspace compiles without SQLx or a
//! running database. Pool setup, session settings, cursors, and cancellation
//! are added in later slices.

use async_trait::async_trait;
use pglens_application::ports::CatalogPort;
use pglens_domain::DomainError;

/// Placeholder catalog.
///
/// TODO: replace with a SQLx pool and a real `SELECT version()` query.
pub struct StubCatalog;

#[async_trait]
impl CatalogPort for StubCatalog {
    async fn server_version(&self) -> Result<String, DomainError> {
        Ok("PostgreSQL (stub, real connection lands in Step 2)".to_string())
    }
}
