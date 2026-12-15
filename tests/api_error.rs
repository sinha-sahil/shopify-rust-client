use shopify_client::common::types::APIError;

#[test]
fn should_display_the_server_errors_when_shopify_returns_them() {
    let error = APIError::ServerError {
        errors: "[THROTTLED] Throttled".to_string(),
    };
    assert_eq!(error.to_string(), "[THROTTLED] Throttled");
}

#[test]
fn should_display_a_fixed_message_when_the_failure_is_local() {
    assert_eq!(
        APIError::FailedToParse.to_string(),
        "unexpected response format"
    );
    assert_eq!(APIError::NetworkError.to_string(), "network error");
}
