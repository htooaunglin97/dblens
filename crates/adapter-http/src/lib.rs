//! Axum delivery adapter.
//!
//! Handlers are intentionally thin: they translate HTTP into application use
//! case calls and application errors into a stable JSON shape. No business
//! logic belongs here.

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Request, State},
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use pglens_application::{ports::CatalogPort, use_cases::Probe};
use pglens_domain::DomainError;
use subtle::ConstantTimeEq;

/// Shared adapter state. Cloned per request; all fields are cheap handles.
#[derive(Clone)]
pub struct AppState {
    /// Startup-generated bearer token. Never persisted.
    pub token: Arc<str>,
    pub catalog: Arc<dyn CatalogPort>,
}

/// Builds the HTTP router.
///
/// `healthz` is public so supervisors can probe liveness. Everything else
/// requires the bearer token.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/api/v1/probe", get(probe))
        .layer(middleware::from_fn_with_state(state.clone(), require_token))
        .with_state(state)
}

async fn healthz() -> &'static str {
    "ok"
}

async fn probe(State(state): State<AppState>) -> Result<impl IntoResponse, ApiError> {
    let result = Probe::new(state.catalog.clone()).execute().await?;
    Ok(Json(result))
}

/// Bearer-token guard.
///
/// Loopback binding is not a security boundary: any website can send requests
/// to `127.0.0.1`. Every request must present the token generated at startup.
///
/// TODO(step-2): Host allowlist (anti DNS-rebinding), Origin allowlist including
/// WebSocket upgrades, `Content-Type` enforcement on mutating routes, and
/// `Sec-Fetch-Site` rejection. See PRD §5.3.
async fn require_token(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    if req.uri().path() == "/healthz" {
        return Ok(next.run(req).await);
    }

    let authorized = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(|candidate| bool::from(candidate.as_bytes().ct_eq(state.token.as_bytes())))
        .unwrap_or(false);

    if authorized {
        Ok(next.run(req).await)
    } else {
        tracing::warn!(path = %req.uri().path(), "rejected unauthenticated request");
        Err(StatusCode::UNAUTHORIZED)
    }
}

/// Maps a [`DomainError`] to the HTTP contract.
pub struct ApiError(pub DomainError);

impl From<DomainError> for ApiError {
    fn from(error: DomainError) -> Self {
        Self(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.0.code.http_status())
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        (status, Json(&self.0)).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    const TOKEN: &str = "test-token";

    struct FixedCatalog;

    #[async_trait]
    impl CatalogPort for FixedCatalog {
        async fn server_version(&self) -> Result<String, DomainError> {
            Ok("PostgreSQL 18.0".to_string())
        }
    }

    fn test_state() -> AppState {
        AppState {
            token: Arc::from(TOKEN),
            catalog: Arc::new(FixedCatalog),
        }
    }

    async fn send(request: Request<Body>) -> Response {
        router(test_state())
            .oneshot(request)
            .await
            .expect("infallible")
    }

    fn probe_request(token: Option<&str>) -> Request<Body> {
        let mut builder = Request::builder().uri("/api/v1/probe");
        if let Some(token) = token {
            builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        builder.body(Body::empty()).expect("valid request")
    }

    #[tokio::test]
    async fn healthz_is_public() {
        let request = Request::builder()
            .uri("/healthz")
            .body(Body::empty())
            .expect("valid request");

        let response = send(request).await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn probe_without_token_is_rejected() {
        let response = send(probe_request(None)).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn probe_with_wrong_token_is_rejected() {
        let response = send(probe_request(Some("not-the-token"))).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn probe_with_valid_token_returns_application_result() {
        let response = send(probe_request(Some(TOKEN))).await;
        assert_eq!(response.status(), StatusCode::OK);

        let bytes = response
            .into_body()
            .collect()
            .await
            .expect("body")
            .to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");

        assert_eq!(json["app_version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(json["server_version"], "PostgreSQL 18.0");
    }
}
