use std::collections::HashMap;

const HMAC_HEADER: &str = "x-shopify-hmac-sha256";
const SHOP_DOMAIN_HEADER: &str = "x-shopify-shop-domain";
const TOPIC_HEADER: &str = "x-shopify-topic";

#[derive(serde::Deserialize, Debug, Clone, serde::Serialize)]
pub struct WebhookCustomer {
    pub id: u64,
    pub email: Option<String>,
    pub phone: Option<String>,
}

#[derive(serde::Deserialize, Debug, Clone, serde::Serialize)]
pub struct DataRequest {
    pub id: u64,
}

#[derive(serde::Deserialize, Debug, Clone, serde::Serialize)]
pub struct CustomersDataRequestPayload {
    pub shop_id: u64,
    pub shop_domain: String,
    pub orders_requested: Vec<u64>,
    pub customer: WebhookCustomer,
    pub data_request: DataRequest,
}

#[derive(serde::Deserialize, Debug, Clone, serde::Serialize)]
pub struct CustomersRedactPayload {
    pub shop_id: u64,
    pub shop_domain: String,
    pub customer: WebhookCustomer,
    pub orders_to_redact: Vec<u64>,
}

#[derive(serde::Deserialize, Debug, Clone, serde::Serialize)]
pub struct ShopRedactPayload {
    pub shop_id: u64,
    pub shop_domain: String,
}

#[derive(serde::Deserialize, Debug, Clone, serde::Serialize)]
pub struct ReturnDeclinePayload {
    pub reason: Option<String>,
    pub note: Option<String>,
}

#[derive(serde::Deserialize, Debug, Clone, serde::Serialize)]
pub struct ReturnWebhookPayload {
    pub id: u64,
    pub admin_graphql_api_id: String,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub decline: Option<ReturnDeclinePayload>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub enum WebhookPayload {
    CustomersDataRequest(CustomersDataRequestPayload),
    CustomersRedact(CustomersRedactPayload),
    ShopRedact(ShopRedactPayload),
    ReturnsApprove(ReturnWebhookPayload),
    ReturnsDecline(ReturnWebhookPayload),
    ReturnsCancel(ReturnWebhookPayload),
    ReturnsClose(ReturnWebhookPayload),
}

#[derive(Debug, Clone)]
pub enum WebhookParseError {
    ParseError(String),
    UnknownWebhookType,
}

impl std::fmt::Display for WebhookParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WebhookParseError::ParseError(msg) => write!(f, "Failed to parse webhook: {}", msg),
            WebhookParseError::UnknownWebhookType => write!(f, "Unknown webhook type"),
        }
    }
}

impl std::error::Error for WebhookParseError {}

#[derive(Debug, Clone, PartialEq)]
pub enum VerificationError {
    MissingHmacHeader,
    InvalidBase64,
    InvalidHmac,
}

#[derive(Debug, Clone)]
pub struct OAuthRedirectParams {
    pub hmac: String,
    pub embedded: String,
    pub host: String,
    pub locale: String,
    pub session: String,
    pub shop: String,
    pub timestamp: String,
    pub id_token: Option<String>,
    pub app_load_id: Option<String>,
}

impl std::fmt::Display for VerificationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VerificationError::MissingHmacHeader => {
                write!(f, "Missing X-Shopify-Hmac-SHA256 header")
            }
            VerificationError::InvalidBase64 => {
                write!(f, "Invalid base64 encoding in HMAC header")
            }
            VerificationError::InvalidHmac => write!(f, "HMAC verification failed"),
        }
    }
}

impl std::error::Error for VerificationError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebhookHeaders<'a> {
    pub hmac: Option<&'a str>,
    pub shop_domain: Option<&'a str>,
    pub topic: Option<&'a str>,
}

impl<'a> WebhookHeaders<'a> {
    pub fn read(headers: &'a HashMap<String, String>) -> Self {
        let find = |name: &str| {
            headers
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(name))
                .map(|(_, value)| value.as_str())
        };
        Self {
            hmac: find(HMAC_HEADER),
            shop_domain: find(SHOP_DOMAIN_HEADER),
            topic: find(TOPIC_HEADER),
        }
    }
}
