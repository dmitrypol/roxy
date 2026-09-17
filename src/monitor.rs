use crate::stats::Stats;
use axum::{Json, Router, http::StatusCode, response::IntoResponse, routing::get};
use chrono::{SecondsFormat, Utc};
use std::io;
use tokio::net::TcpListener;

#[derive(serde::Serialize)]
struct Info {
    version: &'static str,
    git_commit: &'static str,
    process_id: u32,
    architecture: &'static str,
    os: &'static str,
    current_server_time: String,
}

impl Info {
    fn current() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION"),
            git_commit: env!("ROXY_GIT_COMMIT"),
            process_id: std::process::id(),
            architecture: std::env::consts::ARCH,
            os: std::env::consts::OS,
            current_server_time: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
        }
    }
}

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
    (StatusCode::OK, Json(Stats::snapshot()))
}

async fn info_handler() -> impl IntoResponse {
    (StatusCode::OK, Json(Info::current()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn builds_current_info() {
        let info = super::Info::current();
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(info.git_commit, env!("ROXY_GIT_COMMIT"));
        assert_eq!(info.process_id, std::process::id());
        assert_eq!(info.architecture, std::env::consts::ARCH);
        assert_eq!(info.os, std::env::consts::OS);
        let parsed = chrono::DateTime::parse_from_rfc3339(&info.current_server_time).unwrap();
        assert_eq!(parsed.offset().local_minus_utc(), 0);
    }

    #[test]
    fn serializes_info_payload_as_json() {
        let info = super::Info {
            version: "0.1.0",
            git_commit: "test-commit",
            process_id: 1,
            architecture: "test-arch",
            os: "test-os",
            current_server_time: "2026-09-17T12:34:56Z".to_owned(),
        };
        let json = serde_json::to_string(&info).unwrap();
        assert!(json.contains("\"version\":\"0.1.0\""));
        assert!(json.contains("\"current_server_time\":\"2026-09-17T12:34:56Z\""));
    }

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
        assert!(body.contains(&format!("\"process_id\":{}", std::process::id())));
        assert!(body.contains(&format!("\"architecture\":\"{}\"", std::env::consts::ARCH)));
        assert!(body.contains(&format!("\"os\":\"{}\"", std::env::consts::OS)));
        assert!(body.contains("\"current_server_time\":\""));
        let current_server_time = body
            .split("\"current_server_time\":\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        assert_eq!(
            chrono::DateTime::parse_from_rfc3339(current_server_time)
                .unwrap()
                .offset()
                .local_minus_utc(),
            0
        );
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
