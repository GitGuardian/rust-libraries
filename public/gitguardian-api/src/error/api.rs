use std::borrow::Cow;

use http::StatusCode;
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("{status}: {detail}")]
    Status { status: StatusCode, detail: String },
    #[error("failed to deserialize {status} response: {source}")]
    Deserialize {
        status: StatusCode,
        #[source]
        source: serde_json::Error,
    },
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
}
