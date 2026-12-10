use std::thread;
use std::time::Instant;

use bytes::Bytes;
use gitguardian_api::models::page::Page;
use gitguardian_api::{ApiCall, ApiConfig, Paginated};
use http::{HeaderMap, Request, Response};

use crate::error::Error;
use crate::retry::RetryPolicy;

const BODY_LIMIT: u64 = 64 * 1024 * 1024;

/// A blocking client for the GitGuardian API, built on a `ureq` agent.
///
/// Each route is a struct that the client sends. This example scans a text:
///
/// ```no_run
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// use gitguardian_client::api::ApiConfig;
/// use gitguardian_client::api::api::v1::scan::Scan;
/// use gitguardian_client::api::models::document::Document;
/// use gitguardian_client::ureq::Client;
///
/// let api_key = std::env::var("GITGUARDIAN_API_KEY")?;
/// let document = "
///     import urllib.request
///     url = 'http://jen_barber:correcthorsebatterystaple@cake.gitguardian.com/isreal.json'
///     response = urllib.request.urlopen(url)
///     consume(response.read())
/// ";
///
/// let client = Client::new(ApiConfig::new(&api_key)?);
/// let request = Scan::new(Document::new(document));
///
/// match client.send(&request) {
///     Ok(scan_result) => println!("{} policy breaks", scan_result.policy_break_count),
///     Err(error) => eprintln!("{error}"),
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct Client {
    agent: ::ureq::Agent,
    config: ApiConfig,
    retry_policy: RetryPolicy,
}

impl Client {
    /// Returns a client with a new agent that reports error statuses as API errors.
    pub fn new(config: ApiConfig) -> Self {
        Self::with_agent(
            config,
            ::ureq::Agent::config_builder().http_status_as_error(false).build().new_agent(),
        )
    }

    /// The agent is recommended to be built with `http_status_as_error(false)`, so that the
    /// API's error responses are parsed into [`Error::Api`] rather than reported as
    /// transport errors.
    pub fn with_agent(config: ApiConfig, agent: ::ureq::Agent) -> Self {
        Self { agent, config, retry_policy: RetryPolicy::new(0) }
    }

    /// Sets the policy that retries every call of the client.
    ///
    /// ```no_run
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// use std::time::Duration;
    ///
    /// use gitguardian_client::RetryPolicy;
    /// use gitguardian_client::api::ApiConfig;
    /// use gitguardian_client::api::api::v1::quota::RetrieveQuotas;
    /// use gitguardian_client::ureq::Client;
    ///
    /// let api_key = std::env::var("GITGUARDIAN_API_KEY")?;
    /// let policy = RetryPolicy::new(5)
    ///     .with_initial_backoff(Duration::from_secs(1))
    ///     .with_max_backoff(Duration::from_secs(8))
    ///     .with_max_jitter(Duration::from_millis(500));
    /// let client = Client::new(ApiConfig::new(&api_key)?).with_retry_policy(policy);
    ///
    /// let quotas = client.send(&RetrieveQuotas)?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn with_retry_policy(mut self, retry_policy: RetryPolicy) -> Self {
        self.retry_policy = retry_policy;
        self
    }

    /// Returns the configuration every call is built against.
    pub fn config(&self) -> &ApiConfig {
        &self.config
    }

    /// Sends `call` and returns its parsed response.
    ///
    /// This example scans several files in one request:
    ///
    /// ```no_run
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// use std::fs;
    /// use std::path::PathBuf;
    ///
    /// use gitguardian_client::api::ApiConfig;
    /// use gitguardian_client::api::api::v1::multiscan::MultiScan;
    /// use gitguardian_client::api::models::document::Document;
    /// use gitguardian_client::ureq::Client;
    ///
    /// let api_key = std::env::var("GITGUARDIAN_API_KEY")?;
    /// let client = Client::new(ApiConfig::new(&api_key)?);
    /// let paths = [PathBuf::from("config.py"), PathBuf::from("settings.py")];
    ///
    /// let request: MultiScan = paths
    ///     .iter()
    ///     .map(|path| {
    ///         let content = fs::read(path).unwrap_or_default();
    ///         Document::new(String::from_utf8_lossy(&content))
    ///             .with_filename(path.file_name().unwrap_or_default().to_string_lossy())
    ///     })
    ///     .collect();
    ///
    /// let scan = client.send(&request)?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn send<C: ApiCall>(&self, call: &C) -> Result<C::Output, Error> {
        self.send_with_config(call, &self.config)
    }

    /// Sends `call` with `headers` added to those of the configuration.
    ///
    /// A header of `headers` replaces the configuration's header of the same name. The
    /// `Authorization` header always comes from the configuration.
    ///
    /// ```no_run
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// use gitguardian_client::api::ApiConfig;
    /// use gitguardian_client::api::api::v1::quota::RetrieveQuotas;
    /// use gitguardian_client::api::http::{HeaderMap, HeaderValue};
    /// use gitguardian_client::ureq::Client;
    ///
    /// let api_key = std::env::var("GITGUARDIAN_API_KEY")?;
    /// let client = Client::new(ApiConfig::new(&api_key)?);
    /// let mut headers = HeaderMap::new();
    /// headers.insert("x-request-id", HeaderValue::from_static("3f2a"));
    ///
    /// let quotas = client.send_with_headers(&RetrieveQuotas, &headers)?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn send_with_headers<C: ApiCall>(
        &self,
        call: &C,
        headers: &HeaderMap,
    ) -> Result<C::Output, Error> {
        let mut config = self.config.clone();
        config.headers_mut().extend(headers.clone());
        self.send_with_config(call, &config)
    }

    fn send_with_config<C: ApiCall>(
        &self,
        call: &C,
        config: &ApiConfig,
    ) -> Result<C::Output, Error> {
        let request = call.build(config)?;
        let start = Instant::now();
        let mut outcome = self.attempt(&request);
        for retry in 1..=self.retry_policy.max_retries {
            let wait = self.retry_policy.wait_before_retry(retry, request.method(), &outcome);
            let Some(wait) = wait else {
                break;
            };
            if self.retry_policy.max_elapsed.is_some_and(|max| start.elapsed() + wait >= max) {
                break;
            }
            thread::sleep(wait);
            outcome = self.attempt(&request);
        }
        let (parts, mut body) = outcome?.into_parts();
        let bytes = body.with_config().limit(BODY_LIMIT).read_to_vec()?;
        Ok(call.parse(Response::from_parts(parts, Bytes::from(bytes)))?)
    }

    fn attempt(&self, request: &Request<Bytes>) -> Result<Response<::ureq::Body>, ::ureq::Error> {
        self.agent.run(request.clone().map(|body| body.to_vec()))
    }

    /// Returns an iterator over the pages of `call`. It follows the cursor until the last page.
    ///
    /// ```no_run
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// use gitguardian_client::api::ApiConfig;
    /// use gitguardian_client::api::api::v1::team::ListTeams;
    /// use gitguardian_client::ureq::Client;
    ///
    /// let api_key = std::env::var("GITGUARDIAN_API_KEY")?;
    /// let client = Client::new(ApiConfig::new(&api_key)?);
    ///
    /// for page in client.paginate(ListTeams::default()) {
    ///     for team in page?.items {
    ///         println!("{}", team.name);
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn paginate<T, C>(&self, call: C) -> Pages<'_, C>
    where
        C: Paginated<Output = Page<T>>,
    {
        Pages { client: self, call: Some(call) }
    }
}

#[derive(Debug)]
pub struct Pages<'a, C> {
    client: &'a Client,
    call: Option<C>,
}

impl<T, C> Iterator for Pages<'_, C>
where
    C: Paginated<Output = Page<T>>,
{
    type Item = Result<Page<T>, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut call = self.call.take()?;
        match self.client.send(&call) {
            Ok(page) => {
                if let Some(cursor) = page.next.clone() {
                    call.set_cursor(cursor);
                    self.call = Some(call);
                }
                Some(Ok(page))
            }
            Err(error) => Some(Err(error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::net::TcpListener;
    use std::time::Duration;

    use gitguardian_api::api::v1::health::CheckHealth;
    use gitguardian_api::api::v1::scan::Scan;
    use gitguardian_api::error::ApiError;
    use gitguardian_api::models::document::Document;
    use http::StatusCode;
    use yare::parameterized;

    use super::*;

    const BODY: &str = r#"{"detail":"Valid API key."}"#;

    fn serve(replies: &'static [Option<u16>]) -> ApiConfig {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        thread::spawn(move || {
            let mut connections = Vec::new();
            for (request, connection) in listener.incoming().enumerate() {
                let mut connection = connection.unwrap();
                if let Some(status) = replies.get(request).copied().unwrap_or(Some(500)) {
                    write!(
                        connection,
                        "HTTP/1.1 {status} \r\nconnection: close\r\ncontent-length: {}\r\n\r\n{BODY}",
                        BODY.len()
                    )
                    .unwrap();
                }
                connections.push(connection);
            }
        });
        ApiConfig::with_api_url("api-key", &format!("http://{address}").parse().unwrap()).unwrap()
    }

    /// GIVEN a server that answers 503 and then 200
    /// WHEN sending a call with one retry
    /// THEN the call returns the parsed 200 response
    #[test]
    fn retries_a_status_of_the_policy() {
        let client =
            Client::new(serve(&[Some(503), Some(200)])).with_retry_policy(RetryPolicy::new(1));

        let health = client.send(&CheckHealth).unwrap();

        assert_eq!(health.detail, "Valid API key.");
    }

    /// GIVEN a server that answers 503, 503, 502 and then 500
    /// WHEN sending a call with two retries
    /// THEN the call returns the status error of the third response
    #[test]
    fn returns_the_last_response_when_the_retries_are_exhausted() {
        let client = Client::new(serve(&[Some(503), Some(503), Some(502)]))
            .with_retry_policy(RetryPolicy::new(2));

        let error = client.send(&CheckHealth).unwrap_err();

        assert!(matches!(
            error,
            Error::Api(ApiError::Status { status: StatusCode::BAD_GATEWAY, .. })
        ));
    }

    /// GIVEN servers that leave the first request unanswered and answer 200 to the second
    /// WHEN the response timeout of a GET and of a POST with one retry expires
    /// THEN the GET returns the 200 response and the POST returns the timeout
    #[test]
    fn retries_a_response_timeout_except_on_a_post() {
        let agent = ::ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_recv_response(Some(Duration::from_millis(50)))
            .build()
            .new_agent();
        let policy = RetryPolicy::new(1);

        let get = Client::with_agent(serve(&[None, Some(200)]), agent.clone())
            .with_retry_policy(policy.clone())
            .send(&CheckHealth);
        let post = Client::with_agent(serve(&[None, Some(200)]), agent)
            .with_retry_policy(policy)
            .send(&Scan::new(Document::new("text")));

        assert!(get.is_ok());
        assert!(matches!(
            post,
            Err(Error::Ureq(::ureq::Error::Timeout(::ureq::Timeout::RecvResponse)))
        ));
    }

    /// GIVEN a server that leaves the first request unanswered and answers 200 to the second
    /// WHEN the response timeout of a POST with repeatable POST requests expires
    /// THEN the POST reaches the 200 response, whose health body is not a scan result
    #[test]
    fn retries_a_response_timeout_of_a_repeatable_post() {
        let agent = ::ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_recv_response(Some(Duration::from_millis(50)))
            .build()
            .new_agent();

        let post = Client::with_agent(serve(&[None, Some(200)]), agent)
            .with_retry_policy(RetryPolicy::new(1).with_repeatable_posts())
            .send(&Scan::new(Document::new("text")));

        assert!(matches!(
            post,
            Err(Error::Api(ApiError::Deserialize { status: StatusCode::OK, .. }))
        ));
    }

    /// GIVEN a server that leaves the first request unanswered and answers 200 to the second
    /// WHEN the response timeout of a GET expires, with a maximum elapsed time below or
    /// above that timeout
    /// THEN the GET returns the timeout or the 200 response
    #[parameterized(
        below = { Duration::from_millis(10), false },
        above = { Duration::from_secs(10), true },
    )]
    fn starts_no_retry_after_the_maximum_elapsed_time(max_elapsed: Duration, answered: bool) {
        let agent = ::ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_recv_response(Some(Duration::from_millis(50)))
            .build()
            .new_agent();

        let get = Client::with_agent(serve(&[None, Some(200)]), agent)
            .with_retry_policy(RetryPolicy::new(1).with_max_elapsed(max_elapsed))
            .send(&CheckHealth);

        assert_eq!(get.is_ok(), answered);
    }
}
