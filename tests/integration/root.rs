use crate::common::TestApp;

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

    insta::assert_json_snapshot!(body);
}
