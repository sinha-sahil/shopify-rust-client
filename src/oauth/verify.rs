use jsonwebtoken::dangerous::insecure_decode;
use jsonwebtoken::errors::ErrorKind;
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};

use super::types::{SessionTokenClaims, SessionTokenError, VerifiedSessionToken};
use crate::common::shop_url::normalize_shop_url;

pub fn peek_session_token(token: &str) -> Result<SessionTokenClaims, SessionTokenError> {
    insecure_decode::<SessionTokenClaims>(token)
        .map(|data| data.claims)
        .map_err(|_| SessionTokenError::Malformed)
}

pub fn verify_session_token(
    token: &str,
    client_id: &str,
    client_secret: &str,
) -> Result<VerifiedSessionToken, SessionTokenError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_audience(&[client_id]);
    validation.set_required_spec_claims(&["exp", "nbf", "aud"]);
    validation.validate_nbf = true;
    let claims = decode::<SessionTokenClaims>(
        token,
        &DecodingKey::from_secret(client_secret.as_bytes()),
        &validation,
    )
    .map_err(|error| to_session_token_error(error.kind()))?
    .claims;
    let shop_url = normalize_shop_url(&claims.dest).map_err(SessionTokenError::InvalidShop)?;
    if claims.iss != format!("{shop_url}/admin") {
        return Err(SessionTokenError::NotAdminIssued);
    }
    Ok(VerifiedSessionToken { shop_url, claims })
}

fn to_session_token_error(kind: &ErrorKind) -> SessionTokenError {
    match kind {
        ErrorKind::InvalidSignature => SessionTokenError::BadSignature,
        ErrorKind::InvalidAudience => SessionTokenError::WrongAudience,
        ErrorKind::ExpiredSignature => SessionTokenError::Expired,
        ErrorKind::ImmatureSignature => SessionTokenError::NotYetValid,
        _ => SessionTokenError::Malformed,
    }
}
