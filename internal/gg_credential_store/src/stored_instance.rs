use chrono::{DateTime, FixedOffset};

use crate::{AccountToken, TokenInfo};

/// An instance in `auth_config.yaml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredInstance {
    /// The URL as written in the file. It may be malformed.
    pub url: String,
    /// The name of the instance, if it has one.
    pub name: Option<String>,
    /// The lifetime in days of new tokens that the instance sets itself.
    pub default_token_lifetime: Option<u32>,
    /// The account logged in to the instance, if any.
    pub account: Option<StoredAccount>,
}

/// The account logged in to a [`StoredInstance`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredAccount {
    /// The details of the token.
    pub info: TokenInfo,
    /// The expiry date of the token with the offset of the file, if it has one.
    /// `info` holds the same date in UTC.
    pub expire_at: Option<DateTime<FixedOffset>>,
    /// The token, or the fact that it is in the OS store.
    pub token: AccountToken,
}
