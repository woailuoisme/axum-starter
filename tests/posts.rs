mod common;

use common::TestApp;
use laxum::features::posts::handlers::{CreatePostRequest, ListPostsResponse, PostResponse};

#[tokio::test]
async fn test_create_post_success() {
    let app = TestApp::spawn().await;

    let payload = CreatePostRequest {
        title: "Test Title".to_string(),
        body: "Test Body".to_string(),
    };

    let response = app
        .client
        .post(format!("{}/api/v1/posts", app.base_url))
        .json(&payload)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), reqwest::StatusCode::OK);

    let body: PostResponse = response
        .json()
        .await
        .expect("Failed to deserialize response");
    assert_eq!(body.title, "Test Title");
    assert_eq!(body.body, "Test Body");
    assert!(!body.published);
}

#[tokio::test]
async fn test_create_post_bad_request() {
    let app = TestApp::spawn().await;

    // Send invalid JSON body (missing title or body)
    let response = app
        .client
        .post(format!("{}/api/v1/posts", app.base_url))
        .header("Content-Type", "application/json")
        .body(r#"{"title": "Only Title, No Body"}"#)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), reqwest::StatusCode::BAD_REQUEST);

    let error_body: serde_json::Value = response.json().await.expect("Failed to parse error JSON");
    assert!(
        error_body["message"]
            .as_str()
            .unwrap()
            .contains("Bad request error"),
        "Expected error message containing 'Bad request error', but got: {error_body:?}"
    );
}

#[tokio::test]
async fn test_get_post_success() {
    let app = TestApp::spawn().await;

    // First create a post
    let payload = CreatePostRequest {
        title: "To Retrieve".to_string(),
        body: "Retrieve Body".to_string(),
    };

    let create_response = app
        .client
        .post(format!("{}/api/v1/posts", app.base_url))
        .json(&payload)
        .send()
        .await
        .unwrap();

    let created: PostResponse = create_response.json().await.unwrap();

    // Now retrieve it
    let get_response = app
        .client
        .get(format!("{}/api/v1/posts/{}", app.base_url, created.id))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(get_response.status(), reqwest::StatusCode::OK);

    let retrieved: PostResponse = get_response.json().await.unwrap();
    assert_eq!(retrieved.id, created.id);
    assert_eq!(retrieved.title, "To Retrieve");
    assert_eq!(retrieved.body, "Retrieve Body");
    assert!(!retrieved.published);
}

#[tokio::test]
async fn test_get_post_not_found() {
    let app = TestApp::spawn().await;
    let non_existent_id = uuid::Uuid::new_v4();

    let response = app
        .client
        .get(format!("{}/api/v1/posts/{}", app.base_url, non_existent_id))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), reqwest::StatusCode::NOT_FOUND);

    let error_body: serde_json::Value = response.json().await.expect("Failed to parse error JSON");
    assert_eq!(error_body["resource"], "PostModel");
    assert!(error_body["message"].as_str().unwrap().contains(&format!(
        "PostModel with id {non_existent_id} has not been found"
    )));
}

#[tokio::test]
async fn test_list_posts_unfiltered() {
    let app = TestApp::spawn().await;

    // Create two posts
    let post1 = CreatePostRequest {
        title: "Post One".to_string(),
        body: "Body One".to_string(),
    };
    let post2 = CreatePostRequest {
        title: "Post Two".to_string(),
        body: "Body Two".to_string(),
    };

    app.client
        .post(format!("{}/api/v1/posts", app.base_url))
        .json(&post1)
        .send()
        .await
        .unwrap();
    app.client
        .post(format!("{}/api/v1/posts", app.base_url))
        .json(&post2)
        .send()
        .await
        .unwrap();

    // List them
    let response = app
        .client
        .get(format!("{}/api/v1/posts", app.base_url))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), reqwest::StatusCode::OK);

    let list: ListPostsResponse = response
        .json()
        .await
        .expect("Failed to deserialize list response");
    assert_eq!(list.posts.len(), 2);
    assert_eq!(list.posts[0].title, "Post One");
    assert_eq!(list.posts[1].title, "Post Two");
}

#[tokio::test]
async fn test_list_posts_filter_published() {
    let app = TestApp::spawn().await;

    // Create a post
    let post = CreatePostRequest {
        title: "Unpublished Post".to_string(),
        body: "Unpublished Body".to_string(),
    };
    app.client
        .post(format!("{}/api/v1/posts", app.base_url))
        .json(&post)
        .send()
        .await
        .unwrap();

    // Query for published=true (should be empty because by default posts are created with published = false)
    let response_published = app
        .client
        .get(format!("{}/api/v1/posts", app.base_url))
        .query(&[("published", "true")])
        .send()
        .await
        .unwrap();

    let list_published: ListPostsResponse = response_published.json().await.unwrap();
    assert!(list_published.posts.is_empty());

    // Query for published=false (should contain the post)
    let response_unpublished = app
        .client
        .get(format!("{}/api/v1/posts", app.base_url))
        .query(&[("published", "false")])
        .send()
        .await
        .unwrap();

    let list_unpublished: ListPostsResponse = response_unpublished.json().await.unwrap();
    assert_eq!(list_unpublished.posts.len(), 1);
    assert_eq!(list_unpublished.posts[0].title, "Unpublished Post");
}

#[tokio::test]
async fn test_list_posts_filter_title_contains() {
    let app = TestApp::spawn().await;

    // Create posts with distinct titles
    let post1 = CreatePostRequest {
        title: "Apple Pie".to_string(),
        body: "Yummy".to_string(),
    };
    let post2 = CreatePostRequest {
        title: "Banana Split".to_string(),
        body: "Sweet".to_string(),
    };

    app.client
        .post(format!("{}/api/v1/posts", app.base_url))
        .json(&post1)
        .send()
        .await
        .unwrap();
    app.client
        .post(format!("{}/api/v1/posts", app.base_url))
        .json(&post2)
        .send()
        .await
        .unwrap();

    // Query for title_contains="Apple"
    let response = app
        .client
        .get(format!("{}/api/v1/posts", app.base_url))
        .query(&[("title_contains", "Apple")])
        .send()
        .await
        .unwrap();

    let list: ListPostsResponse = response.json().await.unwrap();
    assert_eq!(list.posts.len(), 1);
    assert_eq!(list.posts[0].title, "Apple Pie");
}
