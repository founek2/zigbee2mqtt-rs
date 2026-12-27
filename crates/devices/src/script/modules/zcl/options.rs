//! The options map of a `zcl::` function (`#{ endpoint: 2, manufacturer_code: 0x115f }`).
//!
//! Each function names the keys it reads. Any other key, or a value of the wrong type, is an
//! error, so a misspelled option (herdsman's `manufacturerCode`) isn't silently dropped.

use rhai::{Dynamic, Map};

use crate::script::RhaiResult;
use crate::script::convert::opt_int;
use crate::{Action, ZclAction, ZclOptions};
use model::database::BindTarget;
use protocol::zcl::SendPolicy;

/// herdsman's request options, accepted by every function that sends a request: `profile:
/// 0xc001` (`{profileId}`), `send_policy: "immediate"` (`{sendPolicy}`), `disable_recovery:
/// true` (`{disableRecovery}`), `src_endpoint: 110` (`{srcEndpoint}`), `timeout: 3000`
/// (`{timeout}`, milliseconds), `manufacturer_code` (`()` is herdsman's `{manufacturerCode:
/// null}`: no manufacturer code, not even the cluster's).
pub(super) const REQUEST: &[&str] = &[
    "endpoint",
    "manufacturer_code",
    "profile",
    "send_policy",
    "disable_recovery",
    "src_endpoint",
    "timeout",
];

/// The response flags of a write or a command (`{disableResponse}`,
/// `{disableDefaultResponse}`).
pub(super) const RESPONSE: &[&str] = &["disable_response", "disable_default_response"];

/// Options of the frame itself, for raw-ish frames (Livolo): `tsn: 0xe9`
/// (`{transactionSequenceNumber}`), `reserved_bits: 3` (`{reservedBits}`), `direction:
/// "server_to_client"` (`{direction: 1}`).
pub(super) const FRAME: &[&str] = &["tsn", "reserved_bits", "direction"];

/// `{writeUndiv: true}` of a write: a Write Attributes Undivided, not waited for.
pub(super) const WRITE_UNDIV: &[&str] = &["write_undiv"];

/// `{disableDefaultResponse: false}` of a configure reporting, which herdsman sends with the flag
/// set otherwise.
pub(super) const DEFAULT_RESPONSE: &[&str] = &["disable_default_response"];

pub(super) struct Options<'a> {
    function: &'static str,
    map: &'a Map,
}

impl<'a> Options<'a> {
    /// The options of `function`, which reads the keys of `keys`.
    pub(super) fn new(function: &'static str, map: &'a Map, keys: &[&[&str]]) -> RhaiResult<Self> {
        let known = |k: &str| keys.iter().any(|list| list.contains(&k));
        if let Some(k) = map.keys().find(|k| !known(k)) {
            let expected: Vec<&str> = keys.iter().flat_map(|l| l.iter().copied()).collect();
            return Err(format!(
                "zcl::{function}: unknown option '{k}' (expected one of {})",
                expected.join(", ")
            )
            .into());
        }
        Ok(Self { function, map })
    }

    pub(super) fn int<T: TryFrom<i64>>(&self, key: &str) -> RhaiResult<Option<T>> {
        opt_int(self.map, key, &format!("zcl::{}", self.function))
    }

    pub(super) fn endpoint(&self) -> RhaiResult<Option<u8>> {
        self.int("endpoint")
    }

    /// The manufacturer code of the request; `()` (no code at all) is [`Self::request`]'s.
    pub(super) fn manufacturer_code(&self) -> RhaiResult<Option<u16>> {
        match self.map.get("manufacturer_code") {
            Some(v) if v.is_unit() => Ok(None),
            _ => self.int("manufacturer_code"),
        }
    }

    /// What a binding goes to: the endpoint `target_endpoint` of the device with the IEEE
    /// address `target`, else the group `target_group` (where the function accepts it), else the
    /// coordinator.
    pub(super) fn bind_target(&self) -> RhaiResult<Option<BindTarget>> {
        let target = self.map.get("target").map(ToString::to_string);
        let target = target.map(|t| t.parse().map_err(|e| format!("target '{t}': {e}")));
        match (target.transpose()?, self.int("target_endpoint")?) {
            (Some(ieee), Some(endpoint)) => Ok(Some(BindTarget::Endpoint { ieee, endpoint })),
            // herdsman's `bind(cluster, groupID)`: a number is a group
            (None, None) => Ok(self.int("target_group")?.map(|id| BindTarget::Group { id })),
            _ => Err("target and target_endpoint go together".into()),
        }
    }

    /// `direction: "client_to_server" | "server_to_client"` (`None` without one).
    pub(super) fn server_to_client(&self) -> RhaiResult<Option<bool>> {
        match self
            .map
            .get("direction")
            .map(ToString::to_string)
            .as_deref()
        {
            None => Ok(None),
            Some("client_to_server") => Ok(Some(false)),
            Some("server_to_client") => Ok(Some(true)),
            Some(other) => Err(format!(
                "zcl::{}: direction '{other}', use client_to_server or server_to_client",
                self.function
            )
            .into()),
        }
    }

    pub(super) fn flag(&self, key: &str) -> RhaiResult<bool> {
        match self.map.get(key) {
            None => Ok(false),
            Some(v) => v.as_bool().map_err(|t| {
                format!(
                    "zcl::{}: {key} must be true or false, got {t}",
                    self.function
                )
                .into()
            }),
        }
    }

    /// The request options of [`REQUEST`] besides the endpoint and the manufacturer code.
    fn request(&self) -> RhaiResult<ZclOptions> {
        let send_policy = match self.map.get("send_policy") {
            None => None,
            Some(p) => Some(
                p.clone()
                    .into_immutable_string()
                    .map_err(|t| format!("send_policy must be a string, got {t}"))?
                    .parse::<SendPolicy>()?,
            ),
        };
        // of a command `false` is herdsman's default already
        let default_response = matches!(
            self.function,
            "read" | "write" | "write_local_time" | "report"
        ) && self.map.contains_key("disable_default_response")
            && !self.flag("disable_default_response")?;
        let reserved_bits = self.int::<u8>("reserved_bits")?.unwrap_or(0);
        if reserved_bits > 7 {
            return Err(format!("zcl::{}: reserved_bits is 0 to 7", self.function).into());
        }
        // the answered command's of `command_response`, its own direction of `send_report`
        let (tsn, server_to_client) = match self.function {
            "command_response" => (None, self.server_to_client()?),
            "send_report" => (self.int("tsn")?, None),
            _ => (self.int("tsn")?, self.server_to_client()?),
        };
        Ok(ZclOptions {
            default_response,
            write_undivided: self.flag("write_undiv")?,
            tsn,
            reserved_bits,
            server_to_client,
            profile: self.int("profile")?,
            send_policy,
            disable_recovery: self.flag("disable_recovery")?,
            src_endpoint: self.int("src_endpoint")?,
            timeout_ms: self.int("timeout")?,
            no_manufacturer_code: self
                .map
                .get("manufacturer_code")
                .is_some_and(Dynamic::is_unit),
        })
    }

    /// `action` with the request options; without any it goes as it is.
    pub(super) fn wrap(&self, action: ZclAction) -> RhaiResult<Action> {
        let options = self.request()?;
        if options == ZclOptions::default() {
            return Ok(Action::Zcl(action));
        }
        Ok(Action::WithOptions {
            options,
            action: Box::new(action),
        })
    }
}
