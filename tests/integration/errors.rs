use crate::common::TestApp;
use reqwest::StatusCode;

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
    assert!(response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap()
        .contains("application/json"));

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    insta::assert_json_snapshot!(body);
}

#[tokio::test]
async fn test_405_method_not_allowed_returns_json() {
    let app = TestApp::spawn().await;

    let response = app
        .client
        .post(format!("{}/health/ready", app.base_url))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert!(response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap()
        .contains("application/json"));

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    insta::assert_json_snapshot!(body);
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
    assert!(response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap()
        .contains("application/json"));

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    insta::assert_json_snapshot!(body);
}
