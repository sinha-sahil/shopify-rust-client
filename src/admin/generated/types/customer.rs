use super::common::UserError;
use serde::{Deserialize, Serialize};

/// A customer default email address (replaces the deprecated Customer.email)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerEmailAddress {
    #[serde(rename = "emailAddress")]
    pub email_address: String,
}

/// A customer default phone number (replaces the deprecated Customer.phone)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerPhoneNumber {
    /// E.164
    #[serde(rename = "phoneNumber")]
    pub phone_number: String,
}

/// A customer from a customers search, with the fields that identify them
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerContact {
    /// Customer GID
    pub id: String,
    /// Absent when the customer has no email
    #[serde(rename = "defaultEmailAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_email_address: Option<CustomerEmailAddress>,
    /// Absent when the customer has no phone
    #[serde(rename = "defaultPhoneNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_phone_number: Option<CustomerPhoneNumber>,
    #[serde(rename = "firstName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(rename = "lastName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerContactNodes {
    pub nodes: Vec<CustomerContact>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchCustomersResp {
    pub customers: CustomerContactNodes,
}

/// customerUpdate payload: the updated customer, or why Shopify refused
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerUpdateResult {
    /// Absent when Shopify refused the update
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer: Option<CustomerContact>,
    #[serde(rename = "userErrors")]
    pub user_errors: Vec<UserError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerUpdateResp {
    #[serde(rename = "customerUpdate")]
    pub customer_update: CustomerUpdateResult,
}
