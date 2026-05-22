use axum::{extract::Request, middleware::Next, response::Response};

pub async fn logging_middleware(req: Request, next: Next) -> Response {
    use tracing::Instrument;

    let method = req.method().clone();
    let uri = req
        .uri()
        .path_and_query()
        .map_or("/", |pq| pq.as_str())
        .to_string();
    let request_id = req
        .headers()
        .get("x-request-id")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("")
        .to_string();

    let span = if crate::configs::config().app_debug() {
        tracing::info_span!(
            "request",
            request_id = %request_id,
            method = %method,
            uri = %uri,
        )
    } else {
        tracing::Span::none()
    };

    async move {
        let start = std::time::Instant::now();
        let response = next.run(req).await;
        let latency = start.elapsed();
        let status = response.status().as_u16();
        let canonical_reason = response.status().canonical_reason().unwrap_or("");

        macro_rules! log_request {
            ($level:ident) => {
                tracing::$level!(
                    "\"{} {}\" {} {} in {:?}",
                    method,
                    uri,
                    status,
                    canonical_reason,
                    latency
                )
            };
        }

        if status >= 500 {
            log_request!(error);
        } else if status >= 400 {
            log_request!(warn);
        } else {
            log_request!(info);
        }
        response
    }
    .instrument(span)
    .await
}
