use std::fmt;

use serde::{Deserialize, Serialize};

/// The value of `token` in the file when the token is in the user's OS store.
const OS_STORE_MARKER: &str = "__KEYRING__";

/// The `token` of an account in `auth_config.yaml`. `Debug` does not print it.
#[derive(Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(from = "String", into = "String")]
pub enum AccountToken {
    /// The token, written in the file.
    Cleartext(String),
    /// The token is in the user's OS store.
    InOsStore,
}

impl From<String> for AccountToken {
    fn from(token: String) -> Self {
        if token == OS_STORE_MARKER { Self::InOsStore } else { Self::Cleartext(token) }
    }
}

impl From<AccountToken> for String {
    fn from(token: AccountToken) -> Self {
        match token {
            AccountToken::Cleartext(token) => token,
            AccountToken::InOsStore => OS_STORE_MARKER.to_owned(),
        }
    }
}

impl fmt::Debug for AccountToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cleartext(_) => f.write_str("Cleartext(<redacted>)"),
            Self::InOsStore => f.write_str("InOsStore"),
        }
    }
}
