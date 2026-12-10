use std::borrow::Cow;
use std::fmt;

use bytes::Bytes;
use http::StatusCode;
use serde_json::Value;
use thiserror::Error;

#[derive(Error)]
pub enum ApiError {
    #[error("{status}: {detail}")]
    Status { status: StatusCode, detail: String },
    #[error("failed to deserialize {status} response: {source}")]
    Deserialize {
        status: StatusCode,
        body: Bytes,
        #[source]
        source: serde_json::Error,
    },
}

impl fmt::Debug for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Status { status, detail } => {
                f.debug_struct("Status").field("status", status).field("detail", detail).finish()
            }
            Self::Deserialize { status, source, .. } => f
                .debug_struct("Deserialize")
                .field("status", status)
                .field("source", source)
                .finish_non_exhaustive(),
        }
    }
}

impl ApiError {
    /// Returns the message of the API for a [`Status`](Self::Status) error.
    pub fn detail(&self) -> Option<Cow<'_, str>> {
        let Self::Status { detail: body, .. } = self else {
            return None;
        };
        let Ok(Value::Object(mut fields)) = serde_json::from_str(body) else {
            return Some(Cow::Borrowed(body.trim()));
        };
        for key in ["error", "detail"] {
            if let Some(Value::String(message)) = fields.remove(key) {
                return Some(Cow::Owned(message));
            }
        }
        Some(Cow::Borrowed(body.trim()))
    }

    /// Returns the machine-readable reason of the API for a [`Status`](Self::Status)
    /// error. Few endpoints send one.
    pub fn code(&self) -> Option<String> {
        let Self::Status { detail: body, .. } = self else {
            return None;
        };
        let Ok(Value::Object(mut fields)) = serde_json::from_str(body) else {
            return None;
        };
        let Some(Value::String(code)) = fields.remove("code") else {
            return None;
        };
        Some(code)
    }
}

#[cfg(test)]
mod tests {
    use yare::parameterized;

    use super::*;

    /// GIVEN a status error with a response body
    /// WHEN asking for the detail
    /// THEN it is the first text of `error` and `detail` in a JSON object, and the
    /// trimmed body otherwise
    #[parameterized(
        detail_text = { r#"{"detail": "Invalid API key."}"#, "Invalid API key." },
        error_before_detail = { r#"{"detail": "a detail", "error": "an error"}"#, "an error" },
        error_not_text = { r#"{"error": 7, "detail": "a detail"}"#, "a detail" },
        detail_not_text = { r#"{"detail": ["a", "b"]}"#, r#"{"detail": ["a", "b"]}"# },
        json_list = { r#"[{"detail": "too large"}, {}]"#, r#"[{"detail": "too large"}, {}]"# },
        not_json = { " <html>Bad Gateway</html>\n", "<html>Bad Gateway</html>" },
    )]
    fn detail_of_a_status_error(body: &str, expected: &str) {
        let error = ApiError::Status { status: StatusCode::BAD_REQUEST, detail: body.to_owned() };

        assert_eq!(error.detail().as_deref(), Some(expected));
    }

    /// GIVEN a status error with a response body
    /// WHEN asking for the code
    /// THEN it is the text of `code` in a JSON object, and nothing otherwise
    #[parameterized(
        code_text = { r#"{"detail": "Blocked.", "code": "machine_blocked"}"#, Some("machine_blocked") },
        no_code = { r#"{"detail": "Forbidden."}"#, None },
        code_not_text = { r#"{"detail": "Forbidden.", "code": 42}"#, None },
        json_list = { r#"[{"code": "machine_blocked"}]"#, None },
        not_json = { "<html>Bad Gateway</html>", None },
    )]
    fn code_of_a_status_error(body: &str, expected: Option<&str>) {
        let error = ApiError::Status { status: StatusCode::FORBIDDEN, detail: body.to_owned() };

        assert_eq!(error.code().as_deref(), expected);
    }

    /// GIVEN a deserialize error with a response body
    /// WHEN formatting it for debugging
    /// THEN the text does not hold the body
    #[test]
    fn debug_hides_the_deserialize_body() {
        let body = Bytes::from_static(br#"{"key": "clear-text-key"#);
        let source = serde_json::from_slice::<Value>(&body).unwrap_err();
        let error = ApiError::Deserialize { status: StatusCode::CREATED, body, source };

        assert!(!format!("{error:?}").contains("clear-text-key"));
    }
}
