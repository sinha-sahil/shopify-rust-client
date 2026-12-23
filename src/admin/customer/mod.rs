pub mod remote;

use crate::common::ServiceContext;

use std::sync::Arc;

use crate::{
    admin::generated::types::customer::{CustomerUpdateResp, SearchCustomersResp},
    common::types::{APIError, RequestCallbacks},
};

pub struct CustomerService {
    pub(crate) ctx: ServiceContext,
}

impl CustomerService {
    pub fn new(
        shop_url: Arc<String>,
        version: Arc<String>,
        access_token: Arc<String>,
        callbacks: Arc<RequestCallbacks>,
    ) -> Self {
        Self::with_ctx(ServiceContext::new(
            shop_url,
            version,
            access_token,
            callbacks,
        ))
    }

    pub fn with_ctx(ctx: ServiceContext) -> Self {
        Self { ctx }
    }

    /// Customers matching a Shopify search query, such as `phone:"+919876543210"` or
    /// `email:"priya@example.com"`. Terms can be joined with `OR`. Returns at most `first`.
    pub async fn search(&self, query: &str, first: u32) -> Result<SearchCustomersResp, APIError> {
        remote::search_customers(&self.ctx, query, first).await
    }

    /// Sets the customer's email. Shopify refuses an email another customer has, and says so
    /// in `userErrors` (the response is still a success); check them before trusting `customer`.
    pub async fn update_email(
        &self,
        id: &str,
        email: &str,
    ) -> Result<CustomerUpdateResp, APIError> {
        remote::update_customer_email(&self.ctx, id, email).await
    }
}

#[cfg(test)]
mod tests {
    use crate::admin::generated::types::customer::{CustomerUpdateResp, SearchCustomersResp};

    #[test]
    fn customers_parse_with_the_default_email_and_phone_when_present() {
        let resp: SearchCustomersResp = serde_json::from_str(
            r#"{"customers":{"nodes":[{"id":"gid://shopify/Customer/1","defaultEmailAddress":{"emailAddress":"arnav@example.com"},"defaultPhoneNumber":{"phoneNumber":"+919876543210"},"firstName":"Arnav","lastName":"Khandelwal"}]}}"#,
        )
        .expect("a customers search response");

        let customer = &resp.customers.nodes[0];
        assert_eq!(
            customer
                .default_email_address
                .as_ref()
                .map(|e| e.email_address.as_str()),
            Some("arnav@example.com")
        );
        assert_eq!(
            customer
                .default_phone_number
                .as_ref()
                .map(|p| p.phone_number.as_str()),
            Some("+919876543210")
        );
        assert_eq!(customer.first_name.as_deref(), Some("Arnav"));
    }

    #[test]
    fn customers_parse_when_the_email_or_phone_is_null_or_missing() {
        let resp: SearchCustomersResp = serde_json::from_str(
            r#"{"customers":{"nodes":[{"id":"gid://shopify/Customer/1","defaultEmailAddress":null,"defaultPhoneNumber":{"phoneNumber":"+919876543210"}},{"id":"gid://shopify/Customer/2","defaultEmailAddress":{"emailAddress":"a@example.com"}}]}}"#,
        )
        .expect("a customers search response");

        assert!(resp.customers.nodes[0].default_email_address.is_none());
        assert!(resp.customers.nodes[1].default_phone_number.is_none());
    }

    #[test]
    fn an_empty_search_parses_to_no_customers() {
        let resp: SearchCustomersResp =
            serde_json::from_str(r#"{"customers":{"nodes":[]}}"#).expect("an empty search");

        assert!(resp.customers.nodes.is_empty());
    }

    #[test]
    fn an_update_parses_the_customer_with_its_new_email() {
        let resp: CustomerUpdateResp = serde_json::from_str(
            r#"{"customerUpdate":{"customer":{"id":"gid://shopify/Customer/1","defaultEmailAddress":{"emailAddress":"new@example.com"},"defaultPhoneNumber":{"phoneNumber":"+919876543210"}},"userErrors":[]}}"#,
        )
        .expect("a customerUpdate response");

        let update = resp.customer_update;
        assert!(update.user_errors.is_empty());
        assert_eq!(
            update
                .customer
                .and_then(|c| c.default_email_address)
                .map(|e| e.email_address),
            Some("new@example.com".to_string())
        );
    }

    #[test]
    fn a_refused_update_parses_its_user_errors_and_no_customer() {
        let resp: CustomerUpdateResp = serde_json::from_str(
            r#"{"customerUpdate":{"customer":null,"userErrors":[{"field":["email"],"message":"Email has already been taken"}]}}"#,
        )
        .expect("a refused customerUpdate");

        let update = resp.customer_update;
        assert!(update.customer.is_none());
        assert_eq!(
            update.user_errors[0].message,
            "Email has already been taken"
        );
    }
}
