//! The platform `{ok, data, error}` JSON envelope.
//!
//! Capture and sync both speak it. The HTTP status policy stays with the
//! caller; this module only reads a body that was already accepted.

use serde::Deserialize;

use crate::prelude::*;

/// One platform response body.
#[derive(Debug, Deserialize)]
pub(crate) struct Envelope<T> {
    /// `false` carries [`Envelope::error`] and no data.
    pub ok: bool,
    /// The payload. Absent when `ok` is false, and on a malformed success.
    pub data: Option<T>,
    /// Present when the platform refused the call inside a 2xx or an error status.
    #[serde(default)]
    pub error: Option<ErrorBody>,
}

/// The platform's error object.
#[derive(Debug, Deserialize)]
pub(crate) struct ErrorBody {
    /// Stable slug.
    #[serde(default)]
    pub code: String,
    /// Human text.
    #[serde(default)]
    pub message: String,
}

/// Take `data` out of a successful envelope body.
///
/// # Errors
/// The body is not an envelope, `ok` is false, or `data` is missing. Each
/// names `ctx` and keeps the raw body.
pub(crate) fn parse_data<T: for<'de> Deserialize<'de>>(text: &str, ctx: &str) -> Result<T> {
    let env: Envelope<T> = serde_json::from_str(text)
        .map_err(|e| Error::Other(format!("{ctx}: envelope json: {e}; body: {text}")))?;
    if !env.ok {
        let err = env.error.unwrap_or_else(|| ErrorBody {
            code: "unknown".into(),
            message: text.to_owned(),
        });
        return Err(Error::Other(format!(
            "{ctx}: {} — {}",
            err.code, err.message
        )));
    }
    env.data
        .ok_or_else(|| Error::Other(format!("{ctx}: envelope missing data; body: {text}")))
}
