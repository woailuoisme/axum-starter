mod common;

use common::TestApp;

#[tokio::test]
async fn test_root_route_success() {
    let app = TestApp::spawn().await;

    let response = app
        .client
        .get(&app.base_url)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), reqwest::StatusCode::OK);

    let body: serde_json::Value = response
        .json()
        .await
        .expect("Failed to deserialize response");

    assert_eq!(body["success"], true);
    assert_eq!(body["code"], 200);
    assert_eq!(body["message"], "Success");

    let data = &body["data"];
    assert_eq!(data["name"], "Axum Diesel Starter API");
    assert_eq!(data["version"], "0.1.0");
    assert_eq!(data["status"], "up");
    assert_eq!(data["docs"]["openapi"], "/docs/openapi.json");
    assert_eq!(data["docs"]["redoc"], "/docs/redoc");
    assert_eq!(data["docs"]["scalar"], "/docs/scalar");
}
