use crate::stats::Stats;
use axum::{Router, http::StatusCode, response::IntoResponse, routing::get};
use std::io;
use tokio::net::TcpListener;

pub async fn run_monitor(listener: TcpListener) -> io::Result<()> {
    axum::serve(listener, router())
        .await
        .map_err(io::Error::other)
}

fn router() -> Router {
    Router::new()
        .route("/stats", get(stats_handler))
        .route("/info", get(info_handler))
}

async fn stats_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(axum::http::header::CONTENT_TYPE, "application/json")],
        stats_body(),
    )
}

async fn info_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(axum::http::header::CONTENT_TYPE, "application/json")],
        format!(
            "{{\"version\":\"{}\",\"git_commit\":\"{}\"}}",
            env!("CARGO_PKG_VERSION"),
            env!("ROXY_GIT_COMMIT"),
        ),
    )
}

fn stats_body() -> String {
    let stats = Stats::snapshot();
    format!(
        "{{\"uptime_seconds\":{},\"active_clients\":{},\"total_requests\":{},\"local_commands\":{},\"forwarded_requests\":{},\"upstream_failures\":{}}}",
        stats.uptime_seconds,
        stats.active_clients,
        stats.total_requests,
        stats.local_commands,
        stats.forwarded_requests,
        stats.upstream_failures,
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn builds_an_axum_stats_router() {
        let _router = super::router();
    }

    use super::router;
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    #[tokio::test]
    async fn serves_stats_as_json() {
        let response = router()
            .oneshot(Request::get("/stats").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()["content-type"], "application/json");
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        for field in [
            "\"uptime_seconds\":",
            "\"active_clients\":",
            "\"total_requests\":",
            "\"local_commands\":",
            "\"forwarded_requests\":",
            "\"upstream_failures\":",
        ] {
            assert!(body.contains(field));
        }
    }

    #[tokio::test]
    async fn serves_version_and_git_commit_info() {
        let response = router()
            .oneshot(Request::get("/info").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()["content-type"], "application/json");
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(body.contains("\"version\":\""));
        assert!(body.contains("\"git_commit\":\""));
    }

    #[tokio::test]
    async fn rejects_non_get_and_unknown_paths() {
        let post = router()
            .oneshot(Request::post("/stats").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(post.status(), StatusCode::METHOD_NOT_ALLOWED);

        let other = router()
            .oneshot(Request::get("/other").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(other.status(), StatusCode::NOT_FOUND);
    }
}
