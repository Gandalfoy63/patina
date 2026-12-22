//! Errors the phone app shows: a code the UI translates, and a detail for logs.

use patina_core::api::{ApiErrorBody, ApiErrorCode};
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MobileErrorCode {
    /// No Depot is linked yet.
    NotLinked,
    InvalidInput,
    NotFound,
    /// The Depot or the network did not answer.
    Network,
    /// The Depot no longer accepts this phone's key.
    KeyRefused,
    /// The Depot refused the request or asked to slow down.
    DepotRefused,
    /// The request clashes with what is there, such as a game already installing.
    Conflict,
    /// The phone's keystore could not be reached.
    KeystoreUnavailable,
    Internal,
}

#[derive(Debug, Clone, Serialize, TS, thiserror::Error)]
#[error("{code:?}: {detail}")]
#[ts(export)]
pub struct MobileError {
    pub code: MobileErrorCode,
    pub detail: String,
}

pub type MobileResult<T> = Result<T, MobileError>;

impl MobileError {
    pub fn new(code: MobileErrorCode, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }
}

impl From<reqwest::Error> for MobileError {
    fn from(error: reqwest::Error) -> Self {
        // Without the URL: it carries no secret, but nothing needs it either.
        Self::new(MobileErrorCode::Network, error.without_url().to_string())
    }
}

impl From<std::io::Error> for MobileError {
    fn from(error: std::io::Error) -> Self {
        Self::new(MobileErrorCode::Internal, error.to_string())
    }
}

impl From<patina_depot_link::LinkError> for MobileError {
    fn from(error: patina_depot_link::LinkError) -> Self {
        let code = match error {
            patina_depot_link::LinkError::Invalid(_) => MobileErrorCode::InvalidInput,
            patina_depot_link::LinkError::Tls(_) => MobileErrorCode::Internal,
        };
        Self::new(code, error.to_string())
    }
}

/// What a Depot error answer means for the phone.
pub fn from_depot(status: reqwest::StatusCode, body: Option<ApiErrorBody>) -> MobileError {
    let code = match body.as_ref().map(|body| body.code) {
        Some(ApiErrorCode::Unauthorized) => MobileErrorCode::KeyRefused,
        Some(ApiErrorCode::NotFound) => MobileErrorCode::NotFound,
        Some(
            ApiErrorCode::Forbidden
            | ApiErrorCode::RateLimited
            | ApiErrorCode::QuotaReached
            | ApiErrorCode::SharingAllowanceReached
            | ApiErrorCode::StorageFull,
        ) => MobileErrorCode::DepotRefused,
        Some(ApiErrorCode::InvalidInput) => MobileErrorCode::InvalidInput,
        Some(ApiErrorCode::Conflict) => MobileErrorCode::Conflict,
        Some(ApiErrorCode::Internal) | None => MobileErrorCode::Network,
    };
    let detail = body.map_or_else(
        || format!("the Depot answered {status}"),
        |body| body.message,
    );
    MobileError::new(code, detail)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depot_answers_map_to_what_the_phone_shows() {
        let body = |code| {
            Some(ApiErrorBody {
                code,
                message: "no".to_owned(),
            })
        };
        let status = reqwest::StatusCode::BAD_REQUEST;
        assert_eq!(
            from_depot(status, body(ApiErrorCode::Unauthorized)).code,
            MobileErrorCode::KeyRefused
        );
        assert_eq!(
            from_depot(status, body(ApiErrorCode::Conflict)).code,
            MobileErrorCode::Conflict
        );
        assert_eq!(from_depot(status, None).code, MobileErrorCode::Network);
    }
}
