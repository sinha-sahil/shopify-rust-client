use crate::common::ServiceContext;
use crate::{
    admin::generated::types::customer::{CustomerUpdateResp, SearchCustomersResp},
    common::{http::execute_graphql, types::APIError},
};

use serde_json::json;

const CUSTOMER_FIELDS: &str = r#"
    id
    defaultEmailAddress {
        emailAddress
    }
    defaultPhoneNumber {
        phoneNumber
    }
    firstName
    lastName
"#;

pub async fn search_customers(
    ctx: &ServiceContext,
    query: &str,
    first: u32,
) -> Result<SearchCustomersResp, APIError> {
    let gql = format!(
        r#"
        query SearchCustomers($query: String!, $first: Int!) {{
            customers(first: $first, query: $query) {{
                nodes {{{CUSTOMER_FIELDS}}}
            }}
        }}
    "#
    );

    execute_graphql(ctx, &gql, json!({ "query": query, "first": first })).await
}

pub async fn update_customer_email(
    ctx: &ServiceContext,
    id: &str,
    email: &str,
) -> Result<CustomerUpdateResp, APIError> {
    let gql = format!(
        r#"
        mutation CustomerUpdate($input: CustomerInput!) {{
            customerUpdate(input: $input) {{
                customer {{{CUSTOMER_FIELDS}}}
                userErrors {{
                    field
                    message
                }}
            }}
        }}
    "#
    );

    execute_graphql(ctx, &gql, json!({ "input": { "id": id, "email": email } })).await
}
