use axum::{body::Body, http::Request};
use tower::ServiceExt;
#[tokio::test]
async fn at_02_undangan_tidak_berlaku() {
    dotenvy::from_filename(".env.test").ok();
    let app = rukundata::app::router().await.unwrap();
    let res=app.oneshot(Request::post("/api/v1/invitations/accept").header("origin","http://localhost:5173").header("content-type","application/json").body(Body::from(r#"{"token":"tidak-berlaku","password":"uji-yang-acak","mfa_enrollment":"000000"}"#)).unwrap()).await.unwrap();
    assert_eq!(res.status(), 410);
}
