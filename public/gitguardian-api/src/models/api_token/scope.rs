use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Scope granted to an API token.
///
/// A scope is written as the API names it, for example `incidents:read`. A name that
/// matches no variant parses to [`ApiTokenScope::Other`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ApiTokenScope {
    Scan,
    IncidentsRead,
    IncidentsWrite,
    IncidentsShare,
    MembersRead,
    MembersWrite,
    TeamsRead,
    TeamsWrite,
    AuditLogsRead,
    HoneytokensRead,
    HoneytokensWrite,
    HoneytokensCheck,
    ApiTokensRead,
    ApiTokensWrite,
    IpAllowlistRead,
    IpAllowlistWrite,
    SourcesRead,
    SourcesWrite,
    NhiRead,
    NhiWrite,
    NhiSendInventory,
    NhiWriteVault,
    EndpointsSend,
    EndpointsRead,
    EndpointsEnroll,
    AiDiscoverSend,
    CustomTagsRead,
    CustomTagsWrite,
    SecretsRead,
    SecretsWrite,
    SecretsRevoke,
    ScanCreateIncidents,
    PublicPerimeterRead,
    Other(String),
}

impl fmt::Display for ApiTokenScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Scan => "scan",
            Self::IncidentsRead => "incidents:read",
            Self::IncidentsWrite => "incidents:write",
            Self::IncidentsShare => "incidents:share",
            Self::MembersRead => "members:read",
            Self::MembersWrite => "members:write",
            Self::TeamsRead => "teams:read",
            Self::TeamsWrite => "teams:write",
            Self::AuditLogsRead => "audit_logs:read",
            Self::HoneytokensRead => "honeytokens:read",
            Self::HoneytokensWrite => "honeytokens:write",
            Self::HoneytokensCheck => "honeytokens:check",
            Self::ApiTokensRead => "api_tokens:read",
            Self::ApiTokensWrite => "api_tokens:write",
            Self::IpAllowlistRead => "ip_allowlist:read",
            Self::IpAllowlistWrite => "ip_allowlist:write",
            Self::SourcesRead => "sources:read",
            Self::SourcesWrite => "sources:write",
            Self::NhiRead => "nhi:read",
            Self::NhiWrite => "nhi:write",
            Self::NhiSendInventory => "nhi:send-inventory",
            Self::NhiWriteVault => "nhi:write-vault",
            Self::EndpointsSend => "endpoints:send",
            Self::EndpointsRead => "endpoints:read",
            Self::EndpointsEnroll => "endpoints:enroll",
            Self::AiDiscoverSend => "ai-discover:send",
            Self::CustomTagsRead => "custom_tags:read",
            Self::CustomTagsWrite => "custom_tags:write",
            Self::SecretsRead => "secrets:read",
            Self::SecretsWrite => "secrets:write",
            Self::SecretsRevoke => "secrets:revoke",
            Self::ScanCreateIncidents => "scan:create-incidents",
            Self::PublicPerimeterRead => "public-perimeter:read",
            Self::Other(scope) => scope,
        })
    }
}

impl FromStr for ApiTokenScope {
    type Err = Infallible;

    fn from_str(scope: &str) -> Result<Self, Self::Err> {
        Ok(match scope {
            "scan" => Self::Scan,
            "incidents:read" => Self::IncidentsRead,
            "incidents:write" => Self::IncidentsWrite,
            "incidents:share" => Self::IncidentsShare,
            "members:read" => Self::MembersRead,
            "members:write" => Self::MembersWrite,
            "teams:read" => Self::TeamsRead,
            "teams:write" => Self::TeamsWrite,
            "audit_logs:read" => Self::AuditLogsRead,
            "honeytokens:read" => Self::HoneytokensRead,
            "honeytokens:write" => Self::HoneytokensWrite,
            "honeytokens:check" => Self::HoneytokensCheck,
            "api_tokens:read" => Self::ApiTokensRead,
            "api_tokens:write" => Self::ApiTokensWrite,
            "ip_allowlist:read" => Self::IpAllowlistRead,
            "ip_allowlist:write" => Self::IpAllowlistWrite,
            "sources:read" => Self::SourcesRead,
            "sources:write" => Self::SourcesWrite,
            "nhi:read" => Self::NhiRead,
            "nhi:write" => Self::NhiWrite,
            "nhi:send-inventory" => Self::NhiSendInventory,
            "nhi:write-vault" => Self::NhiWriteVault,
            "endpoints:send" => Self::EndpointsSend,
            "endpoints:read" => Self::EndpointsRead,
            "endpoints:enroll" => Self::EndpointsEnroll,
            "ai-discover:send" => Self::AiDiscoverSend,
            "custom_tags:read" => Self::CustomTagsRead,
            "custom_tags:write" => Self::CustomTagsWrite,
            "secrets:read" => Self::SecretsRead,
            "secrets:write" => Self::SecretsWrite,
            "secrets:revoke" => Self::SecretsRevoke,
            "scan:create-incidents" => Self::ScanCreateIncidents,
            "public-perimeter:read" => Self::PublicPerimeterRead,
            other => Self::Other(other.to_owned()),
        })
    }
}

impl Serialize for ApiTokenScope {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for ApiTokenScope {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let Ok(scope) = String::deserialize(deserializer)?.parse();
        Ok(scope)
    }
}

#[cfg(test)]
mod tests {
    use yare::parameterized;

    use super::*;

    /// GIVEN the name of a scope that has a variant
    /// WHEN parsing the name and writing the scope back
    /// THEN the scope is not `Other` and the text is the name
    #[parameterized(
        scan = { "scan" },
        incidents_read = { "incidents:read" },
        incidents_write = { "incidents:write" },
        incidents_share = { "incidents:share" },
        members_read = { "members:read" },
        members_write = { "members:write" },
        teams_read = { "teams:read" },
        teams_write = { "teams:write" },
        audit_logs_read = { "audit_logs:read" },
        honeytokens_read = { "honeytokens:read" },
        honeytokens_write = { "honeytokens:write" },
        honeytokens_check = { "honeytokens:check" },
        api_tokens_read = { "api_tokens:read" },
        api_tokens_write = { "api_tokens:write" },
        ip_allowlist_read = { "ip_allowlist:read" },
        ip_allowlist_write = { "ip_allowlist:write" },
        sources_read = { "sources:read" },
        sources_write = { "sources:write" },
        nhi_read = { "nhi:read" },
        nhi_write = { "nhi:write" },
        nhi_send_inventory = { "nhi:send-inventory" },
        nhi_write_vault = { "nhi:write-vault" },
        endpoints_send = { "endpoints:send" },
        endpoints_read = { "endpoints:read" },
        endpoints_enroll = { "endpoints:enroll" },
        ai_discover_send = { "ai-discover:send" },
        custom_tags_read = { "custom_tags:read" },
        custom_tags_write = { "custom_tags:write" },
        secrets_read = { "secrets:read" },
        secrets_write = { "secrets:write" },
        secrets_revoke = { "secrets:revoke" },
        scan_create_incidents = { "scan:create-incidents" },
        public_perimeter_read = { "public-perimeter:read" },
    )]
    fn known_scope_round_trips(name: &str) {
        let Ok(scope) = name.parse::<ApiTokenScope>();

        assert!(!matches!(scope, ApiTokenScope::Other(_)), "{scope:?}");
        assert_eq!(scope.to_string(), name);
    }
}
