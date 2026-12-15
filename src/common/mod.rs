pub mod gid;
pub mod http;
pub mod query_filter;
pub mod shop_url;
pub mod types;
pub mod utils;

use std::sync::Arc;

pub const DEFAULT_API_VERSION: &str = "2026-04";

use crate::common::types::RequestCallbacks;

#[derive(Clone)]
pub struct ServiceContext {
    pub shop_url: Arc<String>,
    pub version: Arc<String>,
    pub access_token: Arc<String>,
    pub callbacks: Arc<RequestCallbacks>,
}

impl ServiceContext {
    pub fn new(
        shop_url: Arc<String>,
        version: Arc<String>,
        access_token: Arc<String>,
        callbacks: Arc<RequestCallbacks>,
    ) -> Self {
        Self {
            shop_url,
            version,
            access_token,
            callbacks,
        }
    }
}
