mod common;

use common::TestApp;
use reqwest::header::{ACCEPT_ENCODING, ACCESS_CONTROL_ALLOW_ORIGIN, CONTENT_ENCODING, ORIGIN};
use reqwest::StatusCode;

#[tokio::test]
async fn test_request_id_middleware() {
    let app = TestApp::spawn().await;

    let response = app
        .client
        .get(&app.base_url)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::OK);

    // Verify x-request-id header exists in response
    let request_id_header = response.headers().get("x-request-id");
    assert!(
        request_id_header.is_some(),
        "x-request-id header is missing"
    );

    let request_id_str = request_id_header.unwrap().to_str().unwrap();
    // Verify it is a valid UUID
    assert!(
        uuid::Uuid::parse_str(request_id_str).is_ok(),
        "x-request-id is not a valid UUID: {request_id_str}"
    );
}

#[tokio::test]
async fn test_cors_middleware() {
    let app = TestApp::spawn().await;

    let response = app
        .client
        .get(&app.base_url)
        .header(ORIGIN, "http://localhost:8080")
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::OK);

    // Verify CORS header is present and allows the origin
    let cors_header = response.headers().get(ACCESS_CONTROL_ALLOW_ORIGIN);
    assert!(
        cors_header.is_some(),
        "Access-Control-Allow-Origin header is missing"
    );
    assert_eq!(cors_header.unwrap().to_str().unwrap(), "*");
}

#[tokio::test]
async fn test_compression_middleware() {
    let app = TestApp::spawn().await;

    // Create client that does not auto-decompress response bodies
    let client = reqwest::Client::builder()
        .no_gzip()
        .build()
        .expect("Failed to build custom reqwest client");

    let response = client
        .get(&app.base_url)
        .header(ACCEPT_ENCODING, "gzip")
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::OK);

    // Verify content-encoding header is gzip
    let encoding_header = response.headers().get(CONTENT_ENCODING);
    assert!(
        encoding_header.is_some(),
        "Content-Encoding header is missing"
    );
    assert_eq!(encoding_header.unwrap().to_str().unwrap(), "gzip");
}
