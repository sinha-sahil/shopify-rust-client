use std::error::Error;
use std::fmt;

const MYSHOPIFY_SUFFIX: &str = ".myshopify.com";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidShopUrl(String);

impl fmt::Display for InvalidShopUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Invalid Shopify shop domain: {}", self.0)
    }
}

impl Error for InvalidShopUrl {}

pub fn normalize_shop_url(shop: &str) -> Result<String, InvalidShopUrl> {
    let lowered = shop.trim().to_lowercase();
    let host = lowered
        .strip_prefix("https://")
        .or_else(|| lowered.strip_prefix("http://"))
        .unwrap_or(&lowered)
        .trim_end_matches('/');
    let valid = host
        .strip_suffix(MYSHOPIFY_SUFFIX)
        .is_some_and(|handle| !handle.is_empty() && !handle.contains('.') && !handle.contains('/'));
    if !valid {
        return Err(InvalidShopUrl(shop.to_string()));
    }
    Ok(format!("https://{host}"))
}

pub fn parse_store_handle(shop_url: &str) -> Result<String, InvalidShopUrl> {
    shop_url
        .strip_prefix("https://")
        .unwrap_or(shop_url)
        .trim_end_matches('/')
        .strip_suffix(MYSHOPIFY_SUFFIX)
        .filter(|handle| !handle.is_empty())
        .map(str::to_string)
        .ok_or_else(|| InvalidShopUrl(shop_url.to_string()))
}
