use std::collections::BTreeSet;
use std::hash::{BuildHasher, RandomState};
use std::time::Duration;

use ::ureq::{Body, Timeout};
use http::header::RETRY_AFTER;
use http::{Method, Response, StatusCode};

/// How a client retries a failed call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetryPolicy {
    pub(crate) max_retries: u32,
    initial_backoff: Duration,
    max_backoff: Duration,
    max_jitter: Duration,
    statuses: BTreeSet<StatusCode>,
    repeatable_posts: bool,
    pub(crate) max_elapsed: Option<Duration>,
}

impl RetryPolicy {
    /// Returns a policy that retries the statuses 429, 502, 503 and 504 up to `max_retries`
    /// times without a wait.
    ///
    /// A policy retries a 429 only when its `Retry-After` header holds a number of seconds
    /// no longer than the maximum backoff.
    pub fn new(max_retries: u32) -> Self {
        Self {
            max_retries,
            initial_backoff: Duration::ZERO,
            max_backoff: Duration::from_secs(120),
            max_jitter: Duration::ZERO,
            statuses: BTreeSet::from([
                StatusCode::TOO_MANY_REQUESTS,
                StatusCode::BAD_GATEWAY,
                StatusCode::SERVICE_UNAVAILABLE,
                StatusCode::GATEWAY_TIMEOUT,
            ]),
            repeatable_posts: false,
            max_elapsed: None,
        }
    }

    /// Sets the wait before the second retry.
    pub fn with_initial_backoff(mut self, initial_backoff: Duration) -> Self {
        self.initial_backoff = initial_backoff;
        self
    }

    /// Sets the longest wait of the policy. The default is 120 seconds.
    pub fn with_max_backoff(mut self, max_backoff: Duration) -> Self {
        self.max_backoff = max_backoff;
        self
    }

    /// Sets the longest random duration added to a wait.
    pub fn with_max_jitter(mut self, max_jitter: Duration) -> Self {
        self.max_jitter = max_jitter;
        self
    }

    /// Replaces the response statuses to retry.
    pub fn with_statuses(mut self, statuses: impl IntoIterator<Item = StatusCode>) -> Self {
        self.statuses = statuses.into_iter().collect();
        self
    }

    /// Retries a POST after any timeout, as a GET. By default a POST is not retried after a
    /// timeout during the wait for the response, but a retried status or an I/O error can
    /// still repeat a POST that the server received.
    pub fn with_repeatable_posts(mut self) -> Self {
        self.repeatable_posts = true;
        self
    }

    /// Starts no retry once `max_elapsed` has passed since the first attempt, counting
    /// the wait before the retry. By default only the number of retries is limited.
    pub fn with_max_elapsed(mut self, max_elapsed: Duration) -> Self {
        self.max_elapsed = Some(max_elapsed);
        self
    }

    pub(crate) fn wait_before_retry(
        &self,
        retry: u32,
        method: &Method,
        outcome: &Result<Response<Body>, ::ureq::Error>,
    ) -> Option<Duration> {
        let retry_after: Option<u64> = outcome
            .as_ref()
            .ok()
            .and_then(|response| response.headers().get(RETRY_AFTER))
            .and_then(|value| value.to_str().ok())
            .and_then(|seconds| seconds.trim().parse().ok());
        let too_many_requests = outcome
            .as_ref()
            .is_ok_and(|response| response.status() == StatusCode::TOO_MANY_REQUESTS);
        let retried = match outcome {
            Ok(response) => {
                self.statuses.contains(&response.status())
                    && (!too_many_requests || retry_after.is_some())
            }
            Err(::ureq::Error::StatusCode(code)) => {
                *code != StatusCode::TOO_MANY_REQUESTS.as_u16()
                    && self.statuses.iter().any(|status| status.as_u16() == *code)
            }
            Err(::ureq::Error::Timeout(timeout)) => {
                method != Method::POST
                    || self.repeatable_posts
                    || matches!(
                        timeout,
                        Timeout::Resolve
                            | Timeout::Connect
                            | Timeout::SendRequest
                            | Timeout::SendBody
                            | Timeout::PerWrite
                    )
            }
            Err(error) => matches!(
                error,
                ::ureq::Error::Io(_)
                    | ::ureq::Error::HostNotFound
                    | ::ureq::Error::ConnectionFailed
                    | ::ureq::Error::ConnectProxyFailed(_)
            ),
        };
        if !retried {
            return None;
        }

        if let Some(seconds) = retry_after.filter(|seconds| *seconds > 0) {
            let wait = Duration::from_secs(seconds);
            if too_many_requests && wait > self.max_backoff {
                return None;
            }
            return Some(wait.min(self.max_backoff));
        }

        let Some(doublings) = retry.checked_sub(2) else {
            return Some(Duration::ZERO);
        };
        let backoff = self.initial_backoff.saturating_mul(2u32.saturating_pow(doublings));
        let fraction = RandomState::new().hash_one(retry) as f64 / u64::MAX as f64;
        let jitter = Duration::try_from_secs_f64(self.max_jitter.as_secs_f64() * fraction)
            .unwrap_or(self.max_jitter);
        Some(backoff.saturating_add(jitter).min(self.max_backoff))
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use yare::parameterized;

    use super::*;

    const INITIAL_BACKOFF: Duration = Duration::from_millis(100);

    /// GIVEN a policy with the default statuses
    /// WHEN a request ends in a response
    /// THEN a response without a `Retry-After` header is retried only for the statuses
    /// 502, 503 and 504
    #[parameterized(
        ok = { 200, false },
        too_many_requests = { 429, false },
        internal_server_error = { 500, false },
        bad_gateway = { 502, true },
        service_unavailable = { 503, true },
        gateway_timeout = { 504, true },
    )]
    fn retries_the_statuses_of_the_policy(status: u16, retried: bool) {
        let outcome =
            Ok(Response::builder().status(status).body(Body::builder().data(Vec::new())).unwrap());

        let wait = RetryPolicy::new(1).wait_before_retry(1, &Method::POST, &outcome);

        assert_eq!(wait.is_some(), retried);
    }

    /// GIVEN a policy with the default statuses and a maximum backoff of 60 seconds
    /// WHEN a POST ends in a 429 response
    /// THEN it is retried after the seconds of its `Retry-After` header, and not retried
    /// without a header in seconds or with more seconds than the maximum backoff
    #[parameterized(
        seconds = { Some("2"), Some(Duration::from_secs(2)) },
        maximum = { Some("60"), Some(Duration::from_secs(60)) },
        beyond_the_maximum = { Some("61"), None },
        zero = { Some("0"), Some(Duration::ZERO) },
        date = { Some("Wed, 02 Dec 2026 07:28:00 GMT"), None },
        missing = { None, None },
    )]
    fn retries_too_many_requests_with_retry_after(
        retry_after: Option<&str>,
        expected: Option<Duration>,
    ) {
        let mut response = Response::builder().status(StatusCode::TOO_MANY_REQUESTS);
        if let Some(retry_after) = retry_after {
            response = response.header(RETRY_AFTER, retry_after);
        }
        let outcome = Ok(response.body(Body::builder().data(Vec::new())).unwrap());

        let wait = RetryPolicy::new(1).with_max_backoff(Duration::from_secs(60)).wait_before_retry(
            1,
            &Method::POST,
            &outcome,
        );

        assert_eq!(wait, expected);
    }

    /// GIVEN a policy whose statuses leave out 429
    /// WHEN a request ends in a 429 response with a `Retry-After` header in seconds
    /// THEN it is not retried
    #[test]
    fn does_not_retry_too_many_requests_outside_the_statuses() {
        let response = Response::builder()
            .status(StatusCode::TOO_MANY_REQUESTS)
            .header(RETRY_AFTER, "1")
            .body(Body::builder().data(Vec::new()))
            .unwrap();

        let wait = RetryPolicy::new(1)
            .with_statuses([StatusCode::SERVICE_UNAVAILABLE])
            .wait_before_retry(1, &Method::GET, &Ok(response));

        assert_eq!(wait, None);
    }

    /// GIVEN an agent that reports error statuses as errors
    /// WHEN a request ends in a status error
    /// THEN it is retried only for the statuses of the policy other than 429, whose
    /// `Retry-After` header the error does not carry
    #[parameterized(
        too_many_requests = { 429, false },
        internal_server_error = { 500, false },
        service_unavailable = { 503, true },
    )]
    fn retries_the_statuses_reported_as_errors(status: u16, retried: bool) {
        let outcome = Err(::ureq::Error::StatusCode(status));

        let wait = RetryPolicy::new(1).wait_before_retry(1, &Method::GET, &outcome);

        assert_eq!(wait.is_some(), retried);
    }

    /// GIVEN a GET request
    /// WHEN it ends in a transport error
    /// THEN it is retried only for connection, name resolution, I/O and timeout errors
    #[parameterized(
        io = { ::ureq::Error::Io(io::ErrorKind::ConnectionReset.into()), true },
        timeout = { ::ureq::Error::Timeout(Timeout::RecvResponse), true },
        host_not_found = { ::ureq::Error::HostNotFound, true },
        connection_failed = { ::ureq::Error::ConnectionFailed, true },
        connect_proxy_failed = { ::ureq::Error::ConnectProxyFailed(String::new()), true },
        tls = { ::ureq::Error::Tls("handshake failure"), false },
        bad_uri = { ::ureq::Error::BadUri(String::new()), false },
        body_exceeds_limit = { ::ureq::Error::BodyExceedsLimit(1), false },
    )]
    fn retries_transport_errors(error: ::ureq::Error, retried: bool) {
        let wait = RetryPolicy::new(1).wait_before_retry(1, &Method::GET, &Err(error));

        assert_eq!(wait.is_some(), retried);
    }

    /// GIVEN a POST request
    /// WHEN it ends in a timeout
    /// THEN it is retried only if the timeout cannot expire during the wait for the response
    #[parameterized(
        resolve = { Timeout::Resolve, true },
        connect = { Timeout::Connect, true },
        send_request = { Timeout::SendRequest, true },
        send_body = { Timeout::SendBody, true },
        per_write = { Timeout::PerWrite, true },
        recv_response = { Timeout::RecvResponse, false },
        recv_body = { Timeout::RecvBody, false },
        per_read = { Timeout::PerRead, false },
        per_call = { Timeout::PerCall, false },
        global = { Timeout::Global, false },
    )]
    fn retries_a_post_only_after_an_early_timeout(timeout: Timeout, retried: bool) {
        let outcome = Err(::ureq::Error::Timeout(timeout));

        let wait = RetryPolicy::new(1).wait_before_retry(1, &Method::POST, &outcome);

        assert_eq!(wait.is_some(), retried);
    }

    /// GIVEN a policy with repeatable POST requests
    /// WHEN a POST ends in a timeout during the wait for the response
    /// THEN it is retried
    #[parameterized(
        recv_response = { Timeout::RecvResponse },
        recv_body = { Timeout::RecvBody },
        per_read = { Timeout::PerRead },
        global = { Timeout::Global },
    )]
    fn retries_a_repeatable_post_after_any_timeout(timeout: Timeout) {
        let outcome = Err(::ureq::Error::Timeout(timeout));

        let wait = RetryPolicy::new(1).with_repeatable_posts().wait_before_retry(
            1,
            &Method::POST,
            &outcome,
        );

        assert!(wait.is_some());
    }

    /// GIVEN a policy with an initial backoff of 100 ms and a maximum backoff of 450 ms
    /// WHEN asking for the wait before each retry
    /// THEN the first wait is zero and the later waits double from 100 ms up to 450 ms
    #[parameterized(
        first = { 1, 0 },
        second = { 2, 100 },
        third = { 3, 200 },
        fourth = { 4, 400 },
        fifth = { 5, 450 },
        fortieth = { 40, 450 },
    )]
    fn doubles_the_backoff_up_to_the_maximum(retry: u32, milliseconds: u64) {
        let policy = RetryPolicy::new(40)
            .with_initial_backoff(INITIAL_BACKOFF)
            .with_max_backoff(Duration::from_millis(450));

        let wait = policy.wait_before_retry(retry, &Method::GET, &Err(::ureq::Error::HostNotFound));

        assert_eq!(wait, Some(Duration::from_millis(milliseconds)));
    }

    /// GIVEN a policy with an initial backoff of 100 ms and a maximum jitter of 50 ms
    /// WHEN asking for the wait before the first and the second retry
    /// THEN the first wait is zero and the second is between 100 and 150 ms
    #[test]
    fn adds_the_jitter_after_the_first_retry() {
        let policy = RetryPolicy::new(2)
            .with_initial_backoff(INITIAL_BACKOFF)
            .with_max_jitter(Duration::from_millis(50));
        let outcome = Err(::ureq::Error::HostNotFound);

        let first = policy.wait_before_retry(1, &Method::GET, &outcome).unwrap();
        let second = policy.wait_before_retry(2, &Method::GET, &outcome).unwrap();

        assert_eq!(first, Duration::ZERO);
        assert!((INITIAL_BACKOFF..=Duration::from_millis(150)).contains(&second));
    }

    /// GIVEN a retried status with a `Retry-After` header
    /// WHEN asking for the wait before the second retry
    /// THEN it is the seconds of the header up to the maximum backoff, or the backoff if
    /// the header holds no positive number of seconds
    #[parameterized(
        seconds = { "2", Duration::from_secs(2) },
        beyond_the_maximum = { "300", Duration::from_secs(120) },
        zero = { "0", INITIAL_BACKOFF },
        date = { "Wed, 02 Dec 2026 07:28:00 GMT", INITIAL_BACKOFF },
    )]
    fn waits_as_long_as_retry_after(retry_after: &str, expected: Duration) {
        let response = Response::builder()
            .status(StatusCode::SERVICE_UNAVAILABLE)
            .header(RETRY_AFTER, retry_after)
            .body(Body::builder().data(Vec::new()))
            .unwrap();

        let wait = RetryPolicy::new(2).with_initial_backoff(INITIAL_BACKOFF).wait_before_retry(
            2,
            &Method::GET,
            &Ok(response),
        );

        assert_eq!(wait, Some(expected));
    }
}
