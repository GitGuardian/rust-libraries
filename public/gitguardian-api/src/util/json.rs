use bytes::Bytes;
use http::header::{CONTENT_TYPE, LINK};
use http::{Request, Response, StatusCode};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::error::{ApiError, BuildError};
use crate::models::page::Page;
use crate::util::link::{Rel, cursor};

pub fn json_body<T: Serialize>(
    builder: http::request::Builder,
    value: &T,
) -> Result<Request<Bytes>, BuildError> {
    let body = serde_json::to_vec(value)?;
    Ok(builder.header(CONTENT_TYPE, "application/json").body(Bytes::from(body))?)
}

pub fn form_body<T: Serialize>(
    builder: http::request::Builder,
    value: &T,
) -> Result<Request<Bytes>, BuildError> {
    let body = serde_urlencoded::to_string(value)?;
    Ok(builder.header(CONTENT_TYPE, "application/x-www-form-urlencoded").body(Bytes::from(body))?)
}

fn expect_status(response: &Response<Bytes>, expected: StatusCode) -> Result<(), ApiError> {
    let status = response.status();
    if status == expected {
        return Ok(());
    }
    Err(ApiError::Status {
        status,
        detail: String::from_utf8_lossy(response.body()).trim().to_owned(),
    })
}

pub fn expect_json<T: DeserializeOwned>(
    response: Response<Bytes>,
    expected: StatusCode,
) -> Result<T, ApiError> {
    expect_status(&response, expected)?;
    let (parts, body) = response.into_parts();
    match serde_json::from_slice(&body) {
        Ok(value) => Ok(value),
        Err(source) => Err(ApiError::Deserialize { status: parts.status, body, source }),
    }
}

/// Parses a response that carries no content
pub fn expect_no_content(response: Response<Bytes>, expected: StatusCode) -> Result<(), ApiError> {
    expect_status(&response, expected)
}

/// Parses a JSON response returning paginated results
pub fn expect_json_page<T: DeserializeOwned>(
    response: Response<Bytes>,
    expected: StatusCode,
) -> Result<Page<T>, ApiError> {
    let link = response
        .headers()
        .get_all(LINK)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .collect::<Vec<_>>()
        .join(",");
    let items = expect_json(response, expected)?;
    Ok(Page { items, previous: cursor(&link, Rel::Prev), next: cursor(&link, Rel::Next) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GIVEN a response with the expected status and a body that is not JSON
    /// WHEN parsing it as JSON
    /// THEN the deserialize error holds the body
    #[test]
    fn deserialize_error_holds_the_body() {
        let response = Response::builder()
            .status(StatusCode::OK)
            .body(Bytes::from_static(b"<html>Maintenance</html>"))
            .unwrap();

        let error = expect_json::<u64>(response, StatusCode::OK).unwrap_err();

        let ApiError::Deserialize { status, body, .. } = error else {
            panic!("expected a deserialize error, got {error:?}");
        };
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, Bytes::from_static(b"<html>Maintenance</html>"));
    }
}
