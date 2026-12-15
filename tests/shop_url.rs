use shopify_client::common::shop_url::{normalize_shop_url, parse_store_handle, InvalidShopUrl};

#[test]
fn should_add_https_when_the_host_is_bare() -> Result<(), InvalidShopUrl> {
    assert_eq!(
        normalize_shop_url("mystore.myshopify.com")?,
        "https://mystore.myshopify.com"
    );
    Ok(())
}

#[test]
fn should_keep_https_when_the_url_has_it() -> Result<(), InvalidShopUrl> {
    assert_eq!(
        normalize_shop_url("https://mystore.myshopify.com")?,
        "https://mystore.myshopify.com"
    );
    Ok(())
}

#[test]
fn should_switch_to_https_when_the_url_is_http() -> Result<(), InvalidShopUrl> {
    assert_eq!(
        normalize_shop_url("http://mystore.myshopify.com")?,
        "https://mystore.myshopify.com"
    );
    Ok(())
}

#[test]
fn should_drop_the_trailing_slash_when_the_url_has_one() -> Result<(), InvalidShopUrl> {
    assert_eq!(
        normalize_shop_url("https://mystore.myshopify.com/")?,
        "https://mystore.myshopify.com"
    );
    Ok(())
}

#[test]
fn should_lowercase_and_trim_when_the_host_has_capitals_and_spaces() -> Result<(), InvalidShopUrl> {
    assert_eq!(
        normalize_shop_url("  MoonDust.myshopify.com ")?,
        "https://moondust.myshopify.com"
    );
    Ok(())
}

#[test]
fn should_refuse_when_the_domain_is_not_myshopify() {
    assert!(normalize_shop_url("store.example.com").is_err());
}

#[test]
fn should_refuse_when_the_subdomain_is_nested() {
    assert!(normalize_shop_url("a.b.myshopify.com").is_err());
}

#[test]
fn should_refuse_when_the_handle_is_empty() {
    assert!(normalize_shop_url(".myshopify.com").is_err());
}

#[test]
fn should_name_the_input_when_it_refuses() {
    let error = normalize_shop_url("store.example.com").unwrap_err();
    assert_eq!(
        error.to_string(),
        "Invalid Shopify shop domain: store.example.com"
    );
}

#[test]
fn should_return_the_handle_when_the_url_is_a_shop_url() -> Result<(), InvalidShopUrl> {
    assert_eq!(
        parse_store_handle("https://mystore.myshopify.com")?,
        "mystore"
    );
    Ok(())
}

#[test]
fn should_refuse_when_the_url_is_not_a_shop_url() {
    assert!(parse_store_handle("https://store.example.com").is_err());
}

#[test]
fn should_return_the_handle_when_the_url_is_bare_http_or_capitalised() -> Result<(), InvalidShopUrl>
{
    assert_eq!(parse_store_handle("mystore.myshopify.com")?, "mystore");
    assert_eq!(
        parse_store_handle("http://mystore.myshopify.com")?,
        "mystore"
    );
    assert_eq!(
        parse_store_handle(" https://MyStore.myshopify.com/ ")?,
        "mystore"
    );
    Ok(())
}

#[test]
fn should_refuse_a_handle_when_the_subdomain_is_nested() {
    assert!(parse_store_handle("https://a.b.myshopify.com").is_err());
}
