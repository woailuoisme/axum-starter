use crate::common::TestApp;
use fake::faker::lorem::en::{Sentence, Word};
use fake::Fake;
use laxum::features::posts::handlers::{CreatePostRequest, ListPostsResponse, PostResponse};

fn fake_post() -> CreatePostRequest {
    CreatePostRequest {
        title: Word().fake(),
        body: Sentence(5..10).fake(),
    }
}

#[tokio::test]
async fn test_create_post_success() {
    let app = TestApp::spawn().await;
    let payload = fake_post();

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
    assert_eq!(body.title, payload.title);
    assert_eq!(body.body, payload.body);
    assert!(!body.published);
}

#[tokio::test]
async fn test_create_post_bad_request() {
    let app = TestApp::spawn().await;

    let response = app
        .client
        .post(format!("{}/api/v1/posts", app.base_url))
        .header("Content-Type", "application/json")
        .body(r#"{"title": "Only Title, No Body"}"#)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), reqwest::StatusCode::BAD_REQUEST);

    let body: serde_json::Value = response.json().await.expect("Failed to parse error JSON");
    insta::assert_json_snapshot!(body, { ".message" => "[message]" });
}

#[tokio::test]
async fn test_get_post_success() {
    let app = TestApp::spawn().await;
    let payload = fake_post();

    let created: PostResponse = app
        .client
        .post(format!("{}/api/v1/posts", app.base_url))
        .json(&payload)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();

    let response = app
        .client
        .get(format!("{}/api/v1/posts/{}", app.base_url, created.id))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), reqwest::StatusCode::OK);

    let retrieved: PostResponse = response.json().await.unwrap();
    assert_eq!(retrieved.id, created.id);
    assert_eq!(retrieved.title, payload.title);
    assert_eq!(retrieved.body, payload.body);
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

    let body: serde_json::Value = response.json().await.expect("Failed to parse error JSON");
    insta::assert_json_snapshot!(body, {
        ".message" => "[message]",
        ".resource" => "[resource]",
        ".happened_at" => "[timestamp]",
    });
}

#[tokio::test]
async fn test_list_posts_unfiltered() {
    let app = TestApp::spawn().await;

    let post1 = fake_post();
    let post2 = fake_post();

    let created1: PostResponse = app
        .client
        .post(format!("{}/api/v1/posts", app.base_url))
        .json(&post1)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();

    let created2: PostResponse = app
        .client
        .post(format!("{}/api/v1/posts", app.base_url))
        .json(&post2)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();

    let list: ListPostsResponse = app
        .client
        .get(format!("{}/api/v1/posts", app.base_url))
        .send()
        .await
        .expect("Failed to send request")
        .json()
        .await
        .expect("Failed to deserialize list response");

    assert_eq!(list.posts.len(), 2);
    assert_eq!(list.posts[0].title, created1.title);
    assert_eq!(list.posts[1].title, created2.title);
}

#[tokio::test]
async fn test_list_posts_filter_published() {
    let app = TestApp::spawn().await;

    app.client
        .post(format!("{}/api/v1/posts", app.base_url))
        .json(&fake_post())
        .send()
        .await
        .unwrap();

    // published=true → empty (posts default to unpublished)
    let published: ListPostsResponse = app
        .client
        .get(format!("{}/api/v1/posts", app.base_url))
        .query(&[("published", "true")])
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(published.posts.is_empty());

    // published=false → contains the post
    let unpublished: ListPostsResponse = app
        .client
        .get(format!("{}/api/v1/posts", app.base_url))
        .query(&[("published", "false")])
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(unpublished.posts.len(), 1);
}

#[tokio::test]
async fn test_list_posts_filter_title_contains() {
    let app = TestApp::spawn().await;

    // Use a unique prefix to avoid collisions with other fake titles
    let unique = uuid::Uuid::new_v4().to_string();
    let matching_title = format!("{unique}-apple");
    let other_title = format!("{unique}-banana");

    app.client
        .post(format!("{}/api/v1/posts", app.base_url))
        .json(&CreatePostRequest {
            title: matching_title.clone(),
            body: Sentence(3..6).fake(),
        })
        .send()
        .await
        .unwrap();

    app.client
        .post(format!("{}/api/v1/posts", app.base_url))
        .json(&CreatePostRequest {
            title: other_title,
            body: Sentence(3..6).fake(),
        })
        .send()
        .await
        .unwrap();

    let list: ListPostsResponse = app
        .client
        .get(format!("{}/api/v1/posts", app.base_url))
        .query(&[("title_contains", &matching_title)])
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();

    assert_eq!(list.posts.len(), 1);
    assert_eq!(list.posts[0].title, matching_title);
}
