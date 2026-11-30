use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

use futures_core::Stream;
use gitguardian_api::models::page::Page;
use gitguardian_api::{ApiCall, ApiConfig, Paginated};
use http::{HeaderMap, Response};
use tower_service::Service;

use crate::error::Error;

/// An async client for the GitGuardian API, built on a `reqwest` client.
///
/// `S` can be any HTTP service that `reqwest` requests go through, such as a client with
/// middleware. Each route is a struct that the client sends:
///
/// ```no_run
/// # #[tokio::main]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// use gitguardian_client::api::ApiConfig;
/// use gitguardian_client::api::api::v1::quota::RetrieveQuotas;
/// use gitguardian_client::reqwest::Client;
///
/// let api_key = std::env::var("GITGUARDIAN_API_KEY")?;
/// let client = Client::new(ApiConfig::new(&api_key)?);
///
/// let quotas = client.send(&RetrieveQuotas).await?;
/// println!("{} API calls remaining", quotas.content.remaining);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct Client<S = ::reqwest::Client> {
    http: S,
    config: ApiConfig,
}

impl Client<::reqwest::Client> {
    /// Returns a client with a new `reqwest` client.
    pub fn new(config: ApiConfig) -> Self {
        Self::with_http_client(config, ::reqwest::Client::new())
    }
}

impl<S> Client<S> {
    /// Returns a client that sends its requests through `http`.
    pub fn with_http_client(config: ApiConfig, http: S) -> Self {
        Self { http, config }
    }

    /// Returns the configuration every call is built against.
    pub fn config(&self) -> &ApiConfig {
        &self.config
    }
}

impl<S> Client<S>
where
    for<'a> &'a S: Service<::reqwest::Request, Response = ::reqwest::Response>,
    for<'a> <&'a S as Service<::reqwest::Request>>::Error:
        std::error::Error + Send + Sync + 'static,
{
    /// Sends `call` and returns its parsed response.
    pub async fn send<C: ApiCall>(&self, call: &C) -> Result<C::Output, Error> {
        self.send_with_config(call, &self.config).await
    }

    /// Sends `call` with `headers` added to those of the configuration.
    ///
    /// A header of `headers` replaces the configuration's header of the same name. The
    /// `Authorization` header always comes from the configuration.
    ///
    /// ```no_run
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// use gitguardian_client::api::ApiConfig;
    /// use gitguardian_client::api::api::v1::quota::RetrieveQuotas;
    /// use gitguardian_client::api::http::{HeaderMap, HeaderValue};
    /// use gitguardian_client::reqwest::Client;
    ///
    /// let api_key = std::env::var("GITGUARDIAN_API_KEY")?;
    /// let client = Client::new(ApiConfig::new(&api_key)?);
    /// let mut headers = HeaderMap::new();
    /// headers.insert("x-request-id", HeaderValue::from_static("3f2a"));
    ///
    /// let quotas = client.send_with_headers(&RetrieveQuotas, &headers).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn send_with_headers<C: ApiCall>(
        &self,
        call: &C,
        headers: &HeaderMap,
    ) -> Result<C::Output, Error> {
        let mut config = self.config.clone();
        config.headers_mut().extend(headers.clone());
        self.send_with_config(call, &config).await
    }

    async fn send_with_config<C: ApiCall>(
        &self,
        call: &C,
        config: &ApiConfig,
    ) -> Result<C::Output, Error> {
        let request = call.build(config)?;
        let mut http = &self.http;
        std::future::poll_fn(|cx| http.poll_ready(cx))
            .await
            .map_err(|error| Error::Transport(Box::new(error)))?;
        let response = http
            .call(::reqwest::Request::try_from(request)?)
            .await
            .map_err(|error| Error::Transport(Box::new(error)))?;

        let status = response.status();
        let headers = response.headers().clone();
        let mut out = Response::new(response.bytes().await?);
        *out.status_mut() = status;
        *out.headers_mut() = headers;

        Ok(call.parse(out)?)
    }

    /// Returns a stream over the pages of `call`. It follows the cursor until the last page.
    pub fn paginate<T, C>(&self, call: C) -> Pages<'_, T, C, S>
    where
        C: Paginated<Output = Page<T>> + Send + Sync + Unpin + 'static,
        T: Send + 'static,
    {
        Pages { client: self, state: State::Ready(call) }
    }
}

type Pending<'a, T, C> = Pin<Box<dyn Future<Output = (Result<Page<T>, Error>, C)> + Send + 'a>>;

enum State<'a, T, C> {
    Ready(C),
    InFlight(Pending<'a, T, C>),
    Done,
}

pub struct Pages<'a, T, C, S = ::reqwest::Client> {
    client: &'a Client<S>,
    state: State<'a, T, C>,
}

impl<T, C: fmt::Debug, S: fmt::Debug> fmt::Debug for Pages<'_, T, C, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state: &dyn fmt::Debug = match &self.state {
            State::Ready(call) => call,
            State::InFlight(_) => &"InFlight",
            State::Done => &"Done",
        };
        f.debug_struct("Pages").field("client", &self.client).field("state", state).finish()
    }
}

impl<T, C, S> Stream for Pages<'_, T, C, S>
where
    S: Send + Sync,
    for<'a> &'a S: Service<::reqwest::Request, Response = ::reqwest::Response>,
    for<'a> <&'a S as Service<::reqwest::Request>>::Error:
        std::error::Error + Send + Sync + 'static,
    for<'a> <&'a S as Service<::reqwest::Request>>::Future: Send,
    C: Paginated<Output = Page<T>> + Send + Sync + Unpin + 'static,
    T: Send + 'static,
{
    type Item = Result<Page<T>, Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        let client = this.client;

        let mut pending: Pending<'_, T, C> = match std::mem::replace(&mut this.state, State::Done) {
            State::Ready(call) => Box::pin(async move { (client.send(&call).await, call) }),
            State::InFlight(pending) => pending,
            State::Done => return Poll::Ready(None),
        };

        match pending.as_mut().poll(cx) {
            Poll::Pending => {
                this.state = State::InFlight(pending);
                Poll::Pending
            }
            Poll::Ready((Ok(page), mut call)) => {
                if let Some(cursor) = page.next.clone() {
                    call.set_cursor(cursor);
                    this.state = State::Ready(call);
                }
                Poll::Ready(Some(Ok(page)))
            }
            Poll::Ready((Err(error), _)) => Poll::Ready(Some(Err(error))),
        }
    }
}
