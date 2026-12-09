//! The request tables: each area file lists its `bridge/request/*` names with the type of their
//! payload ([`Request`]), as zigbee2mqtt's extensions list theirs (`requestLookup` of the bridge
//! extension, the bind and groups extensions).

use std::future::Future;
use std::pin::Pin;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value as Json;

use super::Result;
use super::payload::{parse, parse_or};
use crate::z2m::Bridge;

/// A request payload, parsed before [`Request::handle`] runs; a payload that doesn't parse is
/// zigbee2mqtt's `Invalid payload`.
pub(super) trait Request: DeserializeOwned + Send {
    /// The field a payload that is only a string or number fills (`"plug"` is `{BARE: "plug"}`),
    /// where zigbee2mqtt allows it.
    const BARE: Option<&'static str> = None;

    /// The response data; `()` (JavaScript's `undefined`) leaves `data` out.
    type Response: Serialize;

    fn handle(self, bridge: &Bridge) -> impl Future<Output = Result<Self::Response>> + Send;
}

type Reply<'a> = Pin<Box<dyn Future<Output = Result<Json>> + Send + 'a>>;

/// A request of a table: parses the payload, handles it, serializes the response data.
pub(super) type Handler = for<'a> fn(&'a Bridge, &'a Json) -> Reply<'a>;

/// The requests of one area: name below `bridge/request/` (lower case) and handler.
pub(super) type Routes = &'static [(&'static str, Handler)];

/// The [`Handler`] of the request type `R`.
pub(super) fn route<'a, R: Request>(bridge: &'a Bridge, payload: &'a Json) -> Reply<'a> {
    Box::pin(async move {
        let request: R = match R::BARE {
            Some(key) => parse_or(payload, key)?,
            None => parse(payload)?,
        };
        to_json(&request.handle(bridge).await?)
    })
}

/// The handler of `name` in `tables`.
pub(super) fn find(tables: &[Routes], name: &str) -> Option<Handler> {
    tables
        .iter()
        .flat_map(|t| t.iter())
        .find(|(n, _)| *n == name)
        .map(|(_, h)| *h)
}

/// A response's data as JSON (the tables hold handlers of every response type).
pub(super) fn to_json(response: &impl Serialize) -> Result<Json> {
    Ok(serde_json::to_value(response).map_err(anyhow::Error::from)?)
}
