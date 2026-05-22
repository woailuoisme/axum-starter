use crate::common::TestApp;
use fake::faker::internet::en::SafeEmail;
use fake::Fake;
use laxum::core::database::connection::create_pool;
use laxum::features::auth::dto::request::{
    LoginPayload, SendOtpPayload, UpdateProfilePayload, VerifyOtpPayload,
};
use laxum::features::auth::repo::find_otp;
use reqwest::StatusCode;

#[tokio::test]
async fn test_auth_otp_flow_and_protected_routes() {
    let app = TestApp::spawn().await;
    let email: String = SafeEmail().fake();

    // 1. Validation error — invalid email format
    let resp = app
        .client
        .post(format!("{}/api/v1/auth/send-otp-email", app.base_url))
        .json(&SendOtpPayload {
            email: "not-an-email".to_string(),
        })
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body: serde_json::Value = resp.json().await.unwrap();
    insta::assert_json_snapshot!("send_otp_validation_error", body, {
        ".errors.email" => "[errors]",
        ".exception" => "[exception]",
    });

    // 2. Send OTP successfully
    let resp = app
        .client
        .post(format!("{}/api/v1/auth/send-otp-email", app.base_url))
        .json(&SendOtpPayload {
            email: email.clone(),
        })
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let body: serde_json::Value = resp.json().await.unwrap();
    insta::assert_json_snapshot!("send_otp_success", body);

    // 3. Fetch OTP from test DB
    let otp_code = {
        let db_url = format!("sqlite://{}", app.db_path);
        let pool = create_pool(&db_url);
        find_otp(&pool, &email)
            .await
            .expect("Failed to query OTP")
            .expect("OTP not found")
            .code
    };
    assert_eq!(otp_code.len(), 6);

    // 4. Verify OTP — wrong code
    let resp = app
        .client
        .post(format!("{}/api/v1/auth/verify-otp", app.base_url))
        .json(&VerifyOtpPayload {
            email: email.clone(),
            otp: "000000".to_string(),
        })
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let body: serde_json::Value = resp.json().await.unwrap();
    insta::assert_json_snapshot!("verify_otp_invalid", body);

    // 5. Verify OTP — correct code → receive token
    let resp = app
        .client
        .post(format!("{}/api/v1/auth/verify-otp", app.base_url))
        .json(&VerifyOtpPayload {
            email: email.clone(),
            otp: otp_code,
        })
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let body: serde_json::Value = resp.json().await.unwrap();
    insta::assert_json_snapshot!("verify_otp_success", body, {
        ".data.token" => "[token]",
        ".data.user.id" => "[id]",
        ".data.user.email" => "[email]",
        ".data.user.created_at" => "[timestamp]",
        ".data.user.updated_at" => "[timestamp]",
    });

    let token = body["data"]["token"].as_str().unwrap().to_string();

    // 6. GET /auth/me — no token → 401
    let resp = app
        .client
        .get(format!("{}/api/v1/auth/me", app.base_url))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    let body: serde_json::Value = resp.json().await.unwrap();
    insta::assert_json_snapshot!("me_unauthorized", body);

    // 7. GET /auth/me — valid token → 200
    let resp = app
        .client
        .get(format!("{}/api/v1/auth/me", app.base_url))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body: serde_json::Value = resp.json().await.unwrap();
    insta::assert_json_snapshot!("me_success", body, {
        ".data.id" => "[id]",
        ".data.email" => "[email]",
        ".data.created_at" => "[timestamp]",
        ".data.updated_at" => "[timestamp]",
    });

    // 8. PATCH /auth/update-profile
    let new_email: String = SafeEmail().fake();
    let resp = app
        .client
        .patch(format!("{}/api/v1/auth/update-profile", app.base_url))
        .bearer_auth(&token)
        .json(&UpdateProfilePayload {
            email: Some(new_email.clone()),
            password: Some("newpassword123".to_string()),
        })
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let body: serde_json::Value = resp.json().await.unwrap();
    insta::assert_json_snapshot!("update_profile_success", body, {
        ".data.id" => "[id]",
        ".data.email" => "[email]",
        ".data.created_at" => "[timestamp]",
        ".data.updated_at" => "[timestamp]",
    });

    // 9. Sign in with new credentials
    let resp = app
        .client
        .post(format!("{}/api/v1/auth/sign-in", app.base_url))
        .json(&LoginPayload {
            email: new_email.clone(),
            password: "newpassword123".to_string(),
        })
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let body: serde_json::Value = resp.json().await.unwrap();
    insta::assert_json_snapshot!("sign_in_success", body, {
        ".data.token" => "[token]",
        ".data.user.id" => "[id]",
        ".data.user.email" => "[email]",
        ".data.user.created_at" => "[timestamp]",
        ".data.user.updated_at" => "[timestamp]",
    });

    let new_token = body["data"]["token"].as_str().unwrap().to_string();

    // 10. Sign out
    let resp = app
        .client
        .post(format!("{}/api/v1/auth/sign-out", app.base_url))
        .bearer_auth(&new_token)
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let body: serde_json::Value = resp.json().await.unwrap();
    insta::assert_json_snapshot!("sign_out_success", body);
}
