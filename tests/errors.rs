mod common;

use common::TestApp;
use reqwest::StatusCode;
use serde_json::Value;

#[tokio::test]
async fn test_404_fallback_returns_json() {
    let app = TestApp::spawn().await;

    let response = app
        .client
        .get(format!("{}/some-nonexistent-route-path", app.base_url))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    // Check that response is JSON
    assert!(response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap()
        .contains("application/json"));

    let body: Value = response.json().await.expect("Failed to parse JSON");
    assert_eq!(body["success"], false);
    assert_eq!(body["code"], 404);
    assert_eq!(body["message"], "Route not found");
}

#[tokio::test]
async fn test_405_method_not_allowed_returns_json() {
    let app = TestApp::spawn().await;

    // Send POST request to a GET-only route (like /health/ready)
    let response = app
        .client
        .post(format!("{}/health/ready", app.base_url))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

    // Check that response is JSON
    assert!(response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap()
        .contains("application/json"));

    let body: Value = response.json().await.expect("Failed to parse JSON");
    assert_eq!(body["success"], false);
    assert_eq!(body["code"], 405);
    assert!(body["message"]
        .as_str()
        .unwrap()
        .to_lowercase()
        .contains("method not allowed"));
}

#[tokio::test]
async fn test_panic_handling_returns_json() {
    let app = TestApp::spawn().await;

    let response = app
        .client
        .get(format!("{}/debug/panic", app.base_url))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);

    // Check that response is JSON
    assert!(response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap()
        .contains("application/json"));

    let body: Value = response.json().await.expect("Failed to parse JSON");
    assert_eq!(body["success"], false);
    assert_eq!(body["code"], 500);
    assert_eq!(body["message"], "intentional panic");
}
