mod common;

use common::TestApp;
use laxum::core::database::connection::create_pool;
use laxum::features::auth::dto::request::{
    LoginPayload, SendOtpPayload, UpdateProfilePayload, VerifyOtpPayload,
};
use laxum::features::auth::repo::find_otp;
use reqwest::StatusCode;

#[tokio::test]
async fn test_auth_otp_flow_and_protected_routes() {
    let app = TestApp::spawn().await;
    let email = "user@example.com";

    // 1. Test validation error on sending OTP with invalid email
    let invalid_send_payload = SendOtpPayload {
        email: "not-an-email".to_string(),
    };
    let send_val_resp = app
        .client
        .post(format!("{}/api/v1/auth/send-otp-email", app.base_url))
        .json(&invalid_send_payload)
        .send()
        .await
        .unwrap();

    assert_eq!(send_val_resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let val_error_body: serde_json::Value = send_val_resp.json().await.unwrap();
    assert_eq!(val_error_body["success"], false);
    assert_eq!(val_error_body["code"], 422);
    assert!(val_error_body["errors"]["email"].is_array());

    // 2. Send OTP successfully
    let send_payload = SendOtpPayload {
        email: email.to_string(),
    };
    let send_resp = app
        .client
        .post(format!("{}/api/v1/auth/send-otp-email", app.base_url))
        .json(&send_payload)
        .send()
        .await
        .unwrap();

    assert_eq!(send_resp.status(), StatusCode::OK);
    let send_body: serde_json::Value = send_resp.json().await.unwrap();
    assert_eq!(send_body["success"], true);

    // 3. Query the temporary DB to get the generated OTP
    let db_url = format!("sqlite://{}", app.db_path);
    let test_pool = create_pool(&db_url);
    let otp_record = find_otp(&test_pool, email)
        .await
        .expect("Failed to query OTP from test db")
        .expect("OTP not found in test db");

    let otp_code = otp_record.code;
    assert_eq!(otp_code.len(), 6);

    // 4. Verify OTP with invalid code
    let invalid_verify_payload = VerifyOtpPayload {
        email: email.to_string(),
        otp: "000000".to_string(),
    };
    let verify_fail_resp = app
        .client
        .post(format!("{}/api/v1/auth/verify-otp", app.base_url))
        .json(&invalid_verify_payload)
        .send()
        .await
        .unwrap();

    assert_eq!(verify_fail_resp.status(), StatusCode::BAD_REQUEST);
    let verify_fail_body: serde_json::Value = verify_fail_resp.json().await.unwrap();
    assert_eq!(verify_fail_body["success"], false);
    assert_eq!(verify_fail_body["message"], "Invalid OTP");

    // 5. Verify OTP with valid code (creates/registers the user)
    let verify_payload = VerifyOtpPayload {
        email: email.to_string(),
        otp: otp_code,
    };
    let verify_resp = app
        .client
        .post(format!("{}/api/v1/auth/verify-otp", app.base_url))
        .json(&verify_payload)
        .send()
        .await
        .unwrap();

    assert_eq!(verify_resp.status(), StatusCode::OK);
    let login_data: serde_json::Value = verify_resp.json().await.unwrap();
    assert_eq!(login_data["success"], true);

    let token = login_data["data"]["token"]
        .as_str()
        .expect("Token is missing")
        .to_string();
    let user_email = login_data["data"]["user"]["email"].as_str().unwrap();
    assert_eq!(user_email, email);

    // 6. Test GET /auth/me without token
    let me_fail_resp = app
        .client
        .get(format!("{}/api/v1/auth/me", app.base_url))
        .send()
        .await
        .unwrap();
    assert_eq!(me_fail_resp.status(), StatusCode::UNAUTHORIZED);

    // 7. Test GET /auth/me with valid Bearer token
    let me_resp = app
        .client
        .get(format!("{}/api/v1/auth/me", app.base_url))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();

    assert_eq!(me_resp.status(), StatusCode::OK);
    let me_body: serde_json::Value = me_resp.json().await.unwrap();
    assert_eq!(me_body["success"], true);
    assert_eq!(me_body["data"]["email"], email);

    // 8. Test PATCH /auth/update-profile (update password & email)
    let new_email = "new_user@example.com";
    let update_payload = UpdateProfilePayload {
        email: Some(new_email.to_string()),
        password: Some("newpassword123".to_string()),
    };
    let update_resp = app
        .client
        .patch(format!("{}/api/v1/auth/update-profile", app.base_url))
        .bearer_auth(&token)
        .json(&update_payload)
        .send()
        .await
        .unwrap();

    assert_eq!(update_resp.status(), StatusCode::OK);
    let update_body: serde_json::Value = update_resp.json().await.unwrap();
    assert_eq!(update_body["success"], true);
    assert_eq!(update_body["data"]["email"], new_email);

    // 9. Test password login with new credentials
    let login_payload = LoginPayload {
        email: new_email.to_string(),
        password: "newpassword123".to_string(),
    };
    let login_resp = app
        .client
        .post(format!("{}/api/v1/auth/sign-in", app.base_url))
        .json(&login_payload)
        .send()
        .await
        .unwrap();

    assert_eq!(login_resp.status(), StatusCode::OK);
    let new_login_data: serde_json::Value = login_resp.json().await.unwrap();
    assert_eq!(new_login_data["success"], true);
    let new_token = new_login_data["data"]["token"].as_str().unwrap();

    // 10. Test sign out
    let sign_out_resp = app
        .client
        .post(format!("{}/api/v1/auth/sign-out", app.base_url))
        .bearer_auth(new_token)
        .send()
        .await
        .unwrap();

    assert_eq!(sign_out_resp.status(), StatusCode::OK);
    let sign_out_body: serde_json::Value = sign_out_resp.json().await.unwrap();
    assert_eq!(sign_out_body["success"], true);
}
