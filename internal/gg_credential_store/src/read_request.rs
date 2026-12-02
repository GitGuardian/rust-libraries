use std::fmt;

/// What a caller needs from a token in [`CredentialStore::read`](crate::CredentialStore::read).
#[derive(Clone, PartialEq, Eq)]
pub struct ReadRequest {
    /// The scopes the token must grant.
    pub required_scopes: Vec<String>,
    /// Whether the read ignores the machine token and the explicit token, and
    /// returns the user token only.
    pub skip_machine_token: bool,
    /// A token the caller was given, for example in an environment variable.
    /// A read returns it in place of any stored token. An empty token counts
    /// as absent.
    pub explicit_token: Option<String>,
    /// Whether the OS store may ask the user for access to the user token.
    pub interactive: bool,
}

impl Default for ReadRequest {
    fn default() -> Self {
        Self {
            required_scopes: Vec::new(),
            skip_machine_token: false,
            explicit_token: None,
            interactive: true,
        }
    }
}

impl ReadRequest {
    pub fn with_required_scopes(
        mut self,
        required_scopes: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.required_scopes = required_scopes.into_iter().map(Into::into).collect();
        self
    }

    pub fn with_skip_machine_token(mut self, skip_machine_token: bool) -> Self {
        self.skip_machine_token = skip_machine_token;
        self
    }

    pub fn with_explicit_token(mut self, explicit_token: impl Into<String>) -> Self {
        self.explicit_token = Some(explicit_token.into());
        self
    }

    pub fn with_interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }
}

impl fmt::Debug for ReadRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReadRequest")
            .field("required_scopes", &self.required_scopes)
            .field("skip_machine_token", &self.skip_machine_token)
            .field("interactive", &self.interactive)
            .finish_non_exhaustive()
    }
}
