use serde::{Deserialize, Serialize};

/// Credential material of a deployment. For `write`, what to place; for `delete`, the
/// revoked material to match against the file before removing it. AWS methods carry
/// `access_token_id` and `secret_key`, the kubeconfig method `kubeconfig` and
/// `context_name`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct DeploymentToken {
    #[serde(default)]
    pub access_token_id: Option<String>,
    #[serde(default)]
    pub secret_key: Option<String>,
    /// The rendered kubeconfig, with one cluster, user and context.
    #[serde(default)]
    pub kubeconfig: Option<String>,
    /// The name of the context of `kubeconfig`.
    #[serde(default)]
    pub context_name: Option<String>,
}
