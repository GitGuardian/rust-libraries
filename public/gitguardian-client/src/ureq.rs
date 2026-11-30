use bytes::Bytes;
use gitguardian_api::models::page::Page;
use gitguardian_api::{ApiCall, ApiConfig, Paginated};
use http::{HeaderMap, Response};

use crate::error::Error;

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
        Self { agent, config }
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
        let response = self.agent.run(request.map(|body| body.to_vec()))?;

        let (parts, mut body) = response.into_parts();
        let bytes = body.with_config().limit(BODY_LIMIT).read_to_vec()?;

        Ok(call.parse(Response::from_parts(parts, Bytes::from(bytes)))?)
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
