//! Depot API wire types.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Stable, machine-readable error codes returned by the Depot API.
///
/// The launcher branches on the code, never on the message text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ApiErrorCode {
    NotFound,
    Internal,
}

/// Body of every error response from the Depot API.
///
/// The message is written for the person using the launcher. It never holds
/// a file path, SQL, or a stack trace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ApiErrorBody {
    pub code: ApiErrorCode,
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_body_uses_snake_case_codes() {
        let body = ApiErrorBody {
            code: ApiErrorCode::NotFound,
            message: "No such endpoint.".to_owned(),
        };

        let json = serde_json::to_string(&body).expect("error body serializes");

        assert_eq!(
            json,
            r#"{"code":"not_found","message":"No such endpoint."}"#
        );
    }
}
