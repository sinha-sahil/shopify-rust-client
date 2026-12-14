use crate::common::ServiceContext;
use crate::{
    admin::generated::types::customer::SearchCustomersResp,
    common::{http::execute_graphql, types::APIError},
};

use serde_json::json;

pub async fn search_customers(
    ctx: &ServiceContext,
    query: &str,
    first: u32,
) -> Result<SearchCustomersResp, APIError> {
    let gql = r#"
        query SearchCustomers($query: String!, $first: Int!) {
            customers(first: $first, query: $query) {
                nodes {
                    id
                    defaultEmailAddress {
                        emailAddress
                    }
                    defaultPhoneNumber {
                        phoneNumber
                    }
                    firstName
                    lastName
                }
            }
        }
    "#;

    execute_graphql(ctx, gql, json!({ "query": query, "first": first })).await
}
