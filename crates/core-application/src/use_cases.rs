use std::sync::Arc;

use pglens_domain::DomainError;
use serde::Serialize;

use crate::ports::CatalogPort;

/// Response for `GET /api/v1/probe`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProbeResult {
    pub app_version: String,
    pub server_version: String,
}

/// Returns the application version and whatever the catalog port reports.
///
/// This is the wiring check used by the Step 0 skeleton.
pub struct Probe {
    catalog: Arc<dyn CatalogPort>,
}

impl Probe {
    pub fn new(catalog: Arc<dyn CatalogPort>) -> Self {
        Self { catalog }
    }

    pub async fn execute(&self) -> Result<ProbeResult, DomainError> {
        Ok(ProbeResult {
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            server_version: self.catalog.server_version().await?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;

    struct FixedCatalog(&'static str);

    #[async_trait]
    impl CatalogPort for FixedCatalog {
        async fn server_version(&self) -> Result<String, DomainError> {
            Ok(self.0.to_string())
        }
    }

    struct FailingCatalog;

    #[async_trait]
    impl CatalogPort for FailingCatalog {
        async fn server_version(&self) -> Result<String, DomainError> {
            Err(DomainError::new(
                pglens_domain::ErrorCode::ConnectionLost,
                "connection reset",
            ))
        }
    }

    #[tokio::test]
    async fn probe_returns_app_and_server_version() {
        let probe = Probe::new(Arc::new(FixedCatalog("PostgreSQL 18.0")));
        let result = probe.execute().await.expect("probe succeeds");

        assert_eq!(result.app_version, env!("CARGO_PKG_VERSION"));
        assert_eq!(result.server_version, "PostgreSQL 18.0");
    }

    #[tokio::test]
    async fn probe_propagates_port_errors_unchanged() {
        let probe = Probe::new(Arc::new(FailingCatalog));
        let error = probe.execute().await.expect_err("probe fails");

        assert_eq!(error.code, pglens_domain::ErrorCode::ConnectionLost);
        assert_eq!(error.message, "connection reset");
    }
}
