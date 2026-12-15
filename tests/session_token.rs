use jsonwebtoken::{encode, get_current_timestamp, EncodingKey, Header};
use serde_json::{json, Value};
use shopify_client::oauth::{peek_session_token, verify_session_token, SessionTokenError};

const CLIENT_ID: &str = "client-id";
const SECRET: &str = "client-secret";
const SHOP: &str = "https://mystore.myshopify.com";

fn build_claims() -> Value {
    let now = get_current_timestamp();
    json!({
        "iss": format!("{SHOP}/admin"),
        "dest": SHOP,
        "aud": CLIENT_ID,
        "sub": "42",
        "exp": now + 60,
        "nbf": now - 5,
        "iat": now - 5,
        "jti": "jti-1",
        "sid": "sid-1",
    })
}

fn sign(claims: &Value, secret: &str) -> String {
    encode(
        &Header::default(),
        claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .unwrap_or_default()
}

fn with_claim(name: &str, value: Value) -> Value {
    let mut claims = build_claims();
    claims[name] = value;
    claims
}

#[test]
fn should_return_the_shop_when_an_admin_token_is_valid() {
    let verified = verify_session_token(&sign(&build_claims(), SECRET), CLIENT_ID, SECRET);
    assert_eq!(verified.map(|token| token.shop_url), Ok(SHOP.to_string()));
}

#[test]
fn should_normalize_the_shop_when_dest_is_capitalised() {
    let claims = with_claim("dest", json!("https://MyStore.myshopify.com"));
    let verified = verify_session_token(&sign(&claims, SECRET), CLIENT_ID, SECRET);
    assert_eq!(verified.map(|token| token.shop_url), Ok(SHOP.to_string()));
}

#[test]
fn should_refuse_when_the_secret_is_wrong() {
    let result = verify_session_token(&sign(&build_claims(), "other-secret"), CLIENT_ID, SECRET);
    assert_eq!(result, Err(SessionTokenError::BadSignature));
}

#[test]
fn should_refuse_when_the_token_is_for_another_app() {
    let claims = with_claim("aud", json!("other-client"));
    let result = verify_session_token(&sign(&claims, SECRET), CLIENT_ID, SECRET);
    assert_eq!(result, Err(SessionTokenError::WrongAudience));
}

#[test]
fn should_refuse_when_the_token_has_expired() {
    let claims = with_claim("exp", json!(get_current_timestamp() - 600));
    let result = verify_session_token(&sign(&claims, SECRET), CLIENT_ID, SECRET);
    assert_eq!(result, Err(SessionTokenError::Expired));
}

#[test]
fn should_refuse_when_the_token_is_not_valid_yet() {
    let claims = with_claim("nbf", json!(get_current_timestamp() + 600));
    let result = verify_session_token(&sign(&claims, SECRET), CLIENT_ID, SECRET);
    assert_eq!(result, Err(SessionTokenError::NotYetValid));
}

#[test]
fn should_refuse_when_a_checkout_extension_issued_the_token() {
    let claims = with_claim("iss", json!(SHOP));
    let result = verify_session_token(&sign(&claims, SECRET), CLIENT_ID, SECRET);
    assert_eq!(result, Err(SessionTokenError::NotAdminIssued));
}

#[test]
fn should_refuse_when_dest_is_not_a_shop() {
    let claims = with_claim("dest", json!("https://evil.example.com"));
    let result = verify_session_token(&sign(&claims, SECRET), CLIENT_ID, SECRET);
    assert!(matches!(result, Err(SessionTokenError::InvalidShop(_))));
}

#[test]
fn should_refuse_when_nbf_is_missing() {
    let mut claims = build_claims();
    claims.as_object_mut().map(|fields| fields.remove("nbf"));
    let result = verify_session_token(&sign(&claims, SECRET), CLIENT_ID, SECRET);
    assert_eq!(result, Err(SessionTokenError::Malformed));
}

#[test]
fn should_read_the_claims_without_the_secret_when_it_peeks() {
    let claims = peek_session_token(&sign(&build_claims(), "any-secret"));
    assert_eq!(claims.map(|claims| claims.aud), Ok(CLIENT_ID.to_string()));
}

#[test]
fn should_refuse_when_it_peeks_at_garbage() {
    assert_eq!(
        peek_session_token("not.a.token"),
        Err(SessionTokenError::Malformed)
    );
}
