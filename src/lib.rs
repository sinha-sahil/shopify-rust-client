use std::sync::Arc;

pub mod admin;
pub mod common;
pub mod oauth;
#[cfg(feature = "storefront")]
pub mod storefront;
pub mod types;
pub mod webhooks;

pub use admin as services;
pub use common::types::{AfterRequestCallback, BeforeRequestCallback, RequestCallbacks};
pub use common::ServiceContext;

use common::DEFAULT_API_VERSION;

pub struct ShopifyClient {
    pub order: admin::order::Order,
    pub returns: admin::returns::Returns,
    pub product: admin::product::Product,
    pub subscription: admin::subscription::Subscription,
    pub app_installation: admin::app_installation::AppInstallation,
    pub discount: admin::discount::Discount,
    pub cart_transform: admin::cart_transform::CartTransform,
    pub shopify_functions: admin::shopify_functions::ShopifyFunctions,
    pub shop: admin::shop::Shop,
    pub storefront_access_token: admin::storefront_access_token::StorefrontAccessToken,
    pub bulk_operation: admin::bulk_operation::BulkOperation,
    pub theme: admin::theme::ThemeService,
    pub access_scope: admin::access_scope::AccessScope,
    pub locale: admin::locale::LocaleService,
    pub file: admin::file::FileService,
    pub customer: admin::customer::CustomerService,
}

impl ShopifyClient {
    pub fn new(shop_url: String, access_token: String, api_version: Option<String>) -> Self {
        Self::new_with_callbacks(
            shop_url,
            access_token,
            api_version,
            Arc::new(RequestCallbacks::none()),
        )
    }

    pub fn new_with_callbacks(
        shop_url: String,
        access_token: String,
        api_version: Option<String>,
        callbacks: Arc<RequestCallbacks>,
    ) -> Self {
        let api_version = api_version.unwrap_or_else(|| DEFAULT_API_VERSION.to_string());
        let ctx = ServiceContext::new(
            Arc::new(shop_url),
            Arc::new(api_version),
            Arc::new(access_token),
            callbacks,
        );

        ShopifyClient {
            order: admin::order::Order::with_ctx(ctx.clone()),
            returns: admin::returns::Returns::with_ctx(ctx.clone()),
            product: admin::product::Product::with_ctx(ctx.clone()),
            subscription: admin::subscription::Subscription::with_ctx(ctx.clone()),
            app_installation: admin::app_installation::AppInstallation::with_ctx(ctx.clone()),
            discount: admin::discount::Discount::with_ctx(ctx.clone()),
            cart_transform: admin::cart_transform::CartTransform::with_ctx(ctx.clone()),
            shopify_functions: admin::shopify_functions::ShopifyFunctions::with_ctx(ctx.clone()),
            shop: admin::shop::Shop::with_ctx(ctx.clone()),
            storefront_access_token:
                admin::storefront_access_token::StorefrontAccessToken::with_ctx(ctx.clone()),
            bulk_operation: admin::bulk_operation::BulkOperation::with_ctx(ctx.clone()),
            theme: admin::theme::ThemeService::with_ctx(ctx.clone()),
            access_scope: admin::access_scope::AccessScope::with_ctx(ctx.clone()),
            locale: admin::locale::LocaleService::with_ctx(ctx.clone()),
            file: admin::file::FileService::with_ctx(ctx.clone()),
            customer: admin::customer::CustomerService::with_ctx(ctx),
        }
    }
}
