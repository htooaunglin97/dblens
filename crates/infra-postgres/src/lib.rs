//! PostgreSQL infrastructure adapter.
//!
//! Step 0 ships a stub so the vertical slice compiles without SQLx or a live
//! database. The real pool, session bootstrap GUCs (PRD §5.1), cursor
//! pagination, and cancellation land in their own feature branches.

use async_trait::async_trait;
use pglens_application::ports::CatalogPort;
use pglens_domain::DomainError;

/// Placeholder catalog adapter.
///
/// TODO(step-2): replace with a SQLx pool and a real `SELECT version()` probe.
pub struct StubCatalog;

#[async_trait]
impl CatalogPort for StubCatalog {
    async fn server_version(&self) -> Result<String, DomainError> {
        Ok("PostgreSQL (stub — real connection lands in Step 2)".to_string())
    }
}
