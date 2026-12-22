//! The phone's Depot client: the calls the companion needs, over TLS that
//! trusts the pinned certificate from the link (or public roots).

use std::time::Duration;

use patina_core::api::{ApiErrorBody, DepotGame, MeResponse};
use patina_core::remote::{Device, NewRemoteInstall, RemoteInstall};
use serde::de::DeserializeOwned;

use crate::error::{MobileError, MobileErrorCode, MobileResult, from_depot};

const API_PREFIX: &str = "/api/v1";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(8);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone)]
pub struct DepotClient {
    http: reqwest::Client,
    base: String,
    key: String,
}

impl DepotClient {
    pub fn new(url: &str, key: &str, fingerprint: Option<&str>) -> MobileResult<Self> {
        let tls = match fingerprint {
            Some(fingerprint) => patina_depot_link::pinned_tls(fingerprint)?,
            None => patina_depot_link::public_roots_tls()?,
        };
        let http = reqwest::Client::builder()
            .user_agent(concat!("Patina-Mobile/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(REQUEST_TIMEOUT)
            .https_only(true)
            .tls_backend_preconfigured(tls)
            .build()
            .map_err(|error| MobileError::new(MobileErrorCode::Internal, error.to_string()))?;
        Ok(Self {
            http,
            base: format!("{}{API_PREFIX}", url.trim_end_matches('/')),
            key: key.to_owned(),
        })
    }

    async fn check(response: reqwest::Response) -> MobileResult<reqwest::Response> {
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        let body = response.json::<ApiErrorBody>().await.ok();
        Err(from_depot(status, body))
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> MobileResult<T> {
        let response = self
            .http
            .get(format!("{}{path}", self.base))
            .bearer_auth(&self.key)
            .send()
            .await?;
        Ok(Self::check(response).await?.json().await?)
    }

    pub async fn me(&self) -> MobileResult<MeResponse> {
        self.get("/me").await
    }

    pub async fn games(&self) -> MobileResult<Vec<DepotGame>> {
        self.get("/games").await
    }

    pub async fn devices(&self) -> MobileResult<Vec<Device>> {
        self.get("/devices").await
    }

    /// Asks the Depot to send Wake-on-LAN to one of this person's PCs.
    pub async fn wake_device(&self, key_id: i64) -> MobileResult<()> {
        let response = self
            .http
            .post(format!("{}/devices/{key_id}/wake", self.base))
            .bearer_auth(&self.key)
            .send()
            .await?;
        Self::check(response).await.map(|_| ())
    }

    pub async fn remote_installs(&self) -> MobileResult<Vec<RemoteInstall>> {
        self.get("/remote-installs").await
    }

    pub async fn create_remote_install(
        &self,
        request: &NewRemoteInstall,
    ) -> MobileResult<RemoteInstall> {
        let response = self
            .http
            .post(format!("{}/remote-installs", self.base))
            .bearer_auth(&self.key)
            .json(request)
            .send()
            .await?;
        Ok(Self::check(response).await?.json().await?)
    }

    pub async fn cancel_remote_install(&self, install_id: i64) -> MobileResult<()> {
        let response = self
            .http
            .delete(format!("{}/remote-installs/{install_id}", self.base))
            .bearer_auth(&self.key)
            .send()
            .await?;
        Self::check(response).await.map(|_| ())
    }
}
