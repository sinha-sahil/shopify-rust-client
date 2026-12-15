#[cfg(feature = "session-token")]
use std::error::Error;
#[cfg(feature = "session-token")]
use std::fmt;

#[cfg(feature = "session-token")]
use crate::common::shop_url::InvalidShopUrl;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct AccessTokenResponse {
    pub access_token: String,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub expires_in: Option<u64>,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub refresh_token_expires_in: Option<u64>,
}

#[cfg(feature = "session-token")]
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct SessionTokenClaims {
    pub iss: String,
    pub dest: String,
    pub aud: String,
    pub sub: String,
    pub exp: u64,
    pub nbf: u64,
    pub iat: u64,
    pub jti: String,
    pub sid: Option<String>,
}

#[cfg(feature = "session-token")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedSessionToken {
    pub shop_url: String,
    pub claims: SessionTokenClaims,
}

#[cfg(feature = "session-token")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionTokenError {
    Malformed,
    BadSignature,
    WrongAudience,
    Expired,
    NotYetValid,
    InvalidShop(InvalidShopUrl),
    NotAdminIssued,
}

#[cfg(feature = "session-token")]
impl fmt::Display for SessionTokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed => write!(f, "session token is malformed"),
            Self::BadSignature => write!(f, "session token signature does not match"),
            Self::WrongAudience => write!(f, "session token is for another app"),
            Self::Expired => write!(f, "session token has expired"),
            Self::NotYetValid => write!(f, "session token is not valid yet"),
            Self::InvalidShop(error) => write!(f, "session token dest: {error}"),
            Self::NotAdminIssued => write!(f, "session token was not issued by the shop admin"),
        }
    }
}

#[cfg(feature = "session-token")]
impl Error for SessionTokenError {}
