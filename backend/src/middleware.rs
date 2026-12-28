use crate::errors::*;
use axum::{
    extract::Request,
    http::{HeaderMap, HeaderValue, Method},
    middleware::Next,
    response::{IntoResponse, Response},
};
pub fn header<'a>(headers: &'a HeaderMap, name: &str) -> &'a str {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
}
pub async fn protect(req: Request, next: Next) -> Response {
    let mut res = if req.method() != Method::GET
        && (header(req.headers(), "origin").is_empty()
            || header(req.headers(), "origin") != std::env::var("APP_ORIGIN").unwrap_or_default())
    {
        DENIED.into_response()
    } else {
        next.run(req).await
    };
    res.headers_mut()
        .insert("cache-control", HeaderValue::from_static("no-store"));
    res.headers_mut().insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    res
}
