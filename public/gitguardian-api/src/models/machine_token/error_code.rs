use std::convert::Infallible;
use std::str::FromStr;

/// Reason why the enrollment of a machine or the renewal of a machine access token is
/// refused.
///
/// It parses from the text that [`ApiError::code`](crate::error::ApiError::code) returns.
/// A text that matches no variant parses to [`MachineAccessTokenErrorCode::Other`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MachineAccessTokenErrorCode {
    /// A workspace admin blocked the machine.
    MachineBlocked,
    MachineAccessTokenLimitReached,
    MachineAlreadyEnrolled,
    MachineEnrollmentInProgress,
    Other(String),
}

impl FromStr for MachineAccessTokenErrorCode {
    type Err = Infallible;

    fn from_str(code: &str) -> Result<Self, Self::Err> {
        Ok(match code {
            "machine_blocked" => Self::MachineBlocked,
            "machine_access_token_limit_reached" => Self::MachineAccessTokenLimitReached,
            "machine_already_enrolled" => Self::MachineAlreadyEnrolled,
            "machine_enrollment_in_progress" => Self::MachineEnrollmentInProgress,
            other => Self::Other(other.to_owned()),
        })
    }
}

#[cfg(test)]
mod tests {
    use yare::parameterized;

    use super::*;

    /// GIVEN the text of a code
    /// WHEN parsing it
    /// THEN the result is the variant of that code
    #[parameterized(
        machine_blocked = { "machine_blocked", MachineAccessTokenErrorCode::MachineBlocked },
        limit_reached = {
            "machine_access_token_limit_reached",
            MachineAccessTokenErrorCode::MachineAccessTokenLimitReached,
        },
        already_enrolled = {
            "machine_already_enrolled",
            MachineAccessTokenErrorCode::MachineAlreadyEnrolled,
        },
        in_progress = {
            "machine_enrollment_in_progress",
            MachineAccessTokenErrorCode::MachineEnrollmentInProgress,
        },
        unknown = { "quota_exceeded", MachineAccessTokenErrorCode::Other("quota_exceeded".to_owned()) },
    )]
    fn parses_code(text: &str, expected: MachineAccessTokenErrorCode) {
        let Ok(code) = text.parse::<MachineAccessTokenErrorCode>();

        assert_eq!(code, expected);
    }
}
