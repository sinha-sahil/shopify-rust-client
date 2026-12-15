use std::collections::HashMap;

use shopify_client::webhooks::{is_hmac_shaped, verify_hmac_from_headers, WebhookHeaders};

const SECRET: &str = "hush";
const BODY: &[u8] = b"{\"id\":1}";
const BODY_HMAC: &str = "VnKUjZsLuN5iZWjn5EntcBVCF9kMN43LglzCE1/GSeY=";

fn build_headers(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

#[test]
fn should_read_every_webhook_header_when_names_are_in_any_case() {
    let headers = build_headers(&[
        ("X-Shopify-Hmac-SHA256", BODY_HMAC),
        ("x-shopify-shop-domain", "mystore.myshopify.com"),
        ("X-SHOPIFY-TOPIC", "returns/approve"),
    ]);
    assert_eq!(
        WebhookHeaders::read(&headers),
        WebhookHeaders {
            hmac: Some(BODY_HMAC),
            shop_domain: Some("mystore.myshopify.com"),
            topic: Some("returns/approve"),
        }
    );
}

#[test]
fn should_read_none_when_a_header_is_missing() {
    let headers = build_headers(&[("x-shopify-topic", "returns/approve")]);
    let read = WebhookHeaders::read(&headers);
    assert_eq!((read.hmac, read.shop_domain), (None, None));
}

#[test]
fn should_accept_a_base64_sha256_digest_when_it_checks_the_shape() {
    assert!(is_hmac_shaped(BODY_HMAC));
}

#[test]
fn should_refuse_when_the_hmac_is_not_base64_or_not_32_bytes() {
    assert!(!is_hmac_shaped("not base64!"));
    assert!(!is_hmac_shaped("c2hvcnQ="));
    assert!(!is_hmac_shaped(""));
}

#[test]
fn should_verify_the_body_when_the_hmac_header_is_in_any_case() {
    for name in [
        "x-shopify-hmac-sha256",
        "X-Shopify-Hmac-SHA256",
        "X-SHOPIFY-HMAC-SHA256",
    ] {
        let headers = build_headers(&[(name, BODY_HMAC)]);
        assert!(
            verify_hmac_from_headers(&headers, BODY, SECRET).is_ok(),
            "{name}"
        );
    }
}
