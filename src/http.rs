use anyhow::Result;
use axum::{
    Json, Router,
    extract::{Path, Query, Request, State, rejection::QueryRejection},
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use serde_json::json;
use std::{
    net::{Ipv4Addr, SocketAddrV4},
    time::Duration,
};
use yourrss::{
    engine::Engine,
    model::{NewsQuery, QueryError},
};

struct Failure(StatusCode, String);

impl From<anyhow::Error> for Failure {
    fn from(error: anyhow::Error) -> Self {
        if let Some(query) = error.downcast_ref::<QueryError>() {
            Self(StatusCode::BAD_REQUEST, query.to_string())
        } else {
            eprintln!("request failed: {error:#}");
            Self(
                StatusCode::INTERNAL_SERVER_ERROR,
                "local reader error".into(),
            )
        }
    }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        (self.0, Json(json!({"error":self.1}))).into_response()
    }
}

async fn articles(
    State(app): State<Engine>,
    query: Result<Query<NewsQuery>, QueryRejection>,
) -> Result<impl IntoResponse, Failure> {
    let query = query
        .map_err(|e| Failure(StatusCode::BAD_REQUEST, e.body_text()))?
        .0;
    Ok(Json(app.news(query).await?))
}
async fn article(
    State(app): State<Engine>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, Failure> {
    Ok(Json(app.article(id).await?.ok_or_else(|| {
        Failure(StatusCode::NOT_FOUND, "article not found".into())
    })?))
}
async fn sources(State(app): State<Engine>) -> Result<impl IntoResponse, Failure> {
    Ok(Json(app.sources().await?))
}
async fn status(State(app): State<Engine>) -> Result<impl IntoResponse, Failure> {
    Ok(Json(app.status().await?))
}
async fn integrations(State(app): State<Engine>) -> Result<impl IntoResponse, Failure> {
    Ok(Json(app.integrations()?))
}
async fn refresh(State(app): State<Engine>) -> Result<impl IntoResponse, Failure> {
    Ok((
        StatusCode::ACCEPTED,
        Json(json!({"started":app.start_refresh()?})),
    ))
}

async fn local_request(State(port): State<u16>, req: Request, next: Next) -> Response {
    let headers = req.headers();
    let host = headers
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");
    if !(host == format!("127.0.0.1:{port}") || host == format!("localhost:{port}")) {
        return Failure(StatusCode::FORBIDDEN, "unexpected Host".into()).into_response();
    }
    if let Some(origin) = headers.get(header::ORIGIN)
        && origin.as_bytes() != format!("http://{host}").as_bytes()
    {
        return Failure(StatusCode::FORBIDDEN, "cross-origin access denied".into()).into_response();
    }
    let mut res = next.run(req).await;
    let h = res.headers_mut();
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    h.insert(header::CONTENT_SECURITY_POLICY,HeaderValue::from_static("default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'"));
    res
}

pub async fn serve(app: Engine, port: u16, interval: u64) -> Result<()> {
    let listener =
        tokio::net::TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, port)).await?;
    let port = listener.local_addr()?.port();
    let router = Router::new()
        .route(
            "/",
            get(|| async { Html(include_str!("../web/index.html")) }),
        )
        .route(
            "/app.js",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
                    include_str!("../web/app.js"),
                )
            }),
        )
        .route(
            "/style.css",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
                    include_str!("../web/style.css"),
                )
            }),
        )
        .route(
            "/openapi.json",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "application/json")],
                    include_str!("../openapi.json"),
                )
            }),
        )
        .route("/api/v1/articles", get(articles))
        .route("/api/v1/articles/{id}", get(article))
        .route("/api/v1/sources", get(sources))
        .route("/api/v1/status", get(status))
        .route("/api/v1/integrations", get(integrations))
        .route("/api/v1/refresh", post(refresh))
        .with_state(app.clone())
        .layer(middleware::from_fn_with_state(port, local_request));
    eprintln!("YourRSS http://127.0.0.1:{port}/");
    app.start_refresh()?;
    if interval > 0 {
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(interval)).await;
                if let Err(e) = app.start_refresh() {
                    eprintln!("schedule: {e:#}");
                }
            }
        });
    }
    axum::serve(listener, router)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
