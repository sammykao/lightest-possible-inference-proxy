#![forbid(unsafe_code)]
use axum::{body::Body, extract::{State, DefaultBodyLimit}, http::{StatusCode, header}, response::{IntoResponse, Response}, routing::{get, post}, Router};
use std::{env, time::Duration};

#[derive(Clone)]
struct App {
    client: reqwest::Client,
    openai: Option<String>,
    anthropic: Option<String>,
}

async fn forward(app: App, body: Body, claude: bool) -> Response {
    let (url, key) = if claude {
        ("https://api.anthropic.com/v1/messages", app.anthropic.as_deref())
    } else {
        ("https://api.openai.com/v1/responses", app.openai.as_deref())
    };
    let Some(key) = key else { return StatusCode::SERVICE_UNAVAILABLE.into_response(); };
    // Bound the request; stream upstream response without retaining it.
    let bytes = match axum::body::to_bytes(body, 1024 * 1024).await {
        Ok(b) => b,
        Err(_) => return StatusCode::PAYLOAD_TOO_LARGE.into_response(),
    };
    let mut request = app.client.post(url).header("content-type", "application/json").body(bytes);
    request = if claude { request.header("x-api-key", key).header("anthropic-version", "2023-06-01") } else { request.bearer_auth(key) };
    let upstream = match request.send().await {
        Ok(r) => r,
        Err(_) => return StatusCode::BAD_GATEWAY.into_response(),
    };
    let mut response = Response::builder().status(upstream.status());
    for name in [header::CONTENT_TYPE, header::RETRY_AFTER] {
        if let Some(value) = upstream.headers().get(&name) { response = response.header(name, value); }
    }
    response.body(Body::from_stream(upstream.bytes_stream())).unwrap_or_else(|_| StatusCode::BAD_GATEWAY.into_response())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = App {
        client: reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).connect_timeout(Duration::from_secs(10)).timeout(Duration::from_secs(300)).build()?,
        openai: env::var("OPENAI_API_KEY").ok(),
        anthropic: env::var("ANTHROPIC_API_KEY").ok(),
    };
    let router = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/v1/responses", post(|State(a): State<App>, b: Body| forward(a,b,false)))
        .route("/v1/messages", post(|State(a): State<App>, b: Body| forward(a,b,true)))
        .layer(DefaultBodyLimit::max(1024 * 1024))
        .with_state(app);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8787").await?;
    axum::serve(listener, router).await?;
    Ok(())
}
