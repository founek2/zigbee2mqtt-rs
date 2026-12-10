//! Typed cluster specific commands, generated at build time from herdsman's cluster table
//! (`build/zcl_commands.rs`): one module per cluster, one struct per command, so a wrong
//! command or parameter name is a compile error.
//!
//! ```ignore
//! use crate::zcl::specific::{gen_level_ctrl, gen_on_off};
//! let toggle = gen_on_off::Toggle;
//! let level = gen_level_ctrl::MoveToLevel { level: 254, transtime: 10, ..Default::default() };
//! ```
//!
//! The encoding is herdsman's `ZclFrame.writePayloadCluster` for the given values (pinned
//! against [`encode_command`](super::encode_command) by the tests below), with two
//! differences that only matter for values a caller makes up: a parameter with herdsman
//! `conditions` is an `Option`, written when set (the caller follows the condition; trailing
//! optional parameters such as genLevelCtrl's `optionsMask` are left out when `None`), and
//! herdsman's restrictions (`min`, `max`, `maxLen`, ..) are not checked.

use super::commands::extension_field_types;
use super::types::dt;

/// A cluster specific command (client to server) of herdsman's cluster table.
pub trait ClusterCommand {
    /// herdsman's cluster name (`genLevelCtrl`).
    const CLUSTER: &'static str;
    const CLUSTER_ID: u16;
    const ID: u8;
    /// herdsman's command name (`moveToLevel`).
    #[cfg(test)]
    const NAME: &'static str;
    /// Appends the parameters to `out`.
    fn encode(&self, out: &mut Vec<u8>);

    /// The encoded parameters.
    fn payload(&self) -> Vec<u8> {
        let mut out = vec![];
        self.encode(&mut out);
        out
    }

    /// herdsman `response`, for code generic over all commands: `Some` exactly for the
    /// commands implementing [`WithResponse`] (the generator overrides it for them).
    fn response() -> Option<u8> {
        None
    }
}

/// A command herdsman's cluster table lists a `response` for: the command (server to client)
/// answering this one. Generated only for those commands, so code that relies on the answer
/// (checking its status) does not compile for the others.
pub trait WithResponse: ClusterCommand {
    const RESPONSE: u8;
}

/// A command with genLevelCtrl / lightingColorCtrl's trailing `optionsMask` and
/// `optionsOverride` (implemented by the generated commands that have both).
pub trait WithOptions {
    /// herdsman-converters' `optionalParams` of light commands: both 0.
    fn with_options(self) -> Self;
}

/// herdsman `ExtensionFieldSet` of a scene (genScenes `add` / `enhancedAdd`): the values of
/// one cluster, in the order and with the types of herdsman's `EXTENSION_FIELD_SETS_DATA_TYPE`
/// (values beyond those types are not written; herdsman throws for them).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtensionFieldSet {
    pub cluster_id: u16,
    pub values: Vec<u16>,
}

/// herdsman `ThermoTransition` of hvacThermostat `setWeeklySchedule`.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(test, derive(serde::Serialize))]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
pub struct ThermoTransition {
    /// Minutes since midnight
    pub transition_time: u16,
    #[cfg_attr(test, serde(skip_serializing_if = "Option::is_none"))]
    pub heat_setpoint: Option<i16>,
    #[cfg_attr(test, serde(skip_serializing_if = "Option::is_none"))]
    pub cool_setpoint: Option<i16>,
}

/// herdsman `TuyaDataPointValue`.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct TuyaDatapointValue {
    pub dp: u8,
    pub datatype: u8,
    pub data: Vec<u8>,
}

/// `BuffaloZcl` writers of the generated `encode`s.
mod put {
    use super::{
        ExtensionFieldSet, ThermoTransition, TuyaDatapointValue, dt, extension_field_types,
    };

    pub(super) fn bool(out: &mut Vec<u8>, v: &bool) {
        out.push(u8::from(*v));
    }

    pub(super) fn u8(out: &mut Vec<u8>, v: &u8) {
        out.push(*v);
    }

    pub(super) fn u16(out: &mut Vec<u8>, v: &u16) {
        out.extend_from_slice(&v.to_le_bytes());
    }

    pub(super) fn u24(out: &mut Vec<u8>, v: &u32) {
        out.extend_from_slice(&v.to_le_bytes()[..3]);
    }

    pub(super) fn u32(out: &mut Vec<u8>, v: &u32) {
        out.extend_from_slice(&v.to_le_bytes());
    }

    pub(super) fn i8(out: &mut Vec<u8>, v: &i8) {
        out.extend_from_slice(&v.to_le_bytes());
    }

    pub(super) fn i16(out: &mut Vec<u8>, v: &i16) {
        out.extend_from_slice(&v.to_le_bytes());
    }

    /// A length prefixed string; at most 255 bytes are written.
    fn prefixed(out: &mut Vec<u8>, bytes: &[u8]) {
        let bytes = &bytes[..bytes.len().min(255)];
        out.push(u8::try_from(bytes.len()).unwrap_or(u8::MAX));
        out.extend_from_slice(bytes);
    }

    pub(super) fn octet_str(out: &mut Vec<u8>, v: &[u8]) {
        prefixed(out, v);
    }

    pub(super) fn char_str(out: &mut Vec<u8>, v: &str) {
        prefixed(out, v.as_bytes());
    }

    pub(super) fn ieee(out: &mut Vec<u8>, v: &u64) {
        out.extend_from_slice(&v.to_le_bytes());
    }

    pub(super) fn key(out: &mut Vec<u8>, v: &[u8; 16]) {
        out.extend_from_slice(v);
    }

    pub(super) fn bytes(out: &mut Vec<u8>, v: &[u8]) {
        out.extend_from_slice(v);
    }

    pub(super) fn list_u16(out: &mut Vec<u8>, v: &[u16]) {
        v.iter().for_each(|v| u16(out, v));
    }

    pub(super) fn extension_field_sets(out: &mut Vec<u8>, sets: &[ExtensionFieldSet]) {
        for set in sets {
            let types = extension_field_types(set.cluster_id);
            u16(out, &set.cluster_id);
            let values: Vec<(u8, u16)> = types
                .iter()
                .copied()
                .zip(set.values.iter().copied())
                .collect();
            let len: usize = values
                .iter()
                .map(|(t, _)| if *t == dt::UINT16 { 2 } else { 1 })
                .sum();
            u8(out, &u8::try_from(len).unwrap_or(u8::MAX));
            for (t, v) in values {
                if t == dt::UINT16 {
                    u16(out, &v);
                } else {
                    out.push(v.to_le_bytes()[0]);
                }
            }
        }
    }

    pub(super) fn thermo_transitions(out: &mut Vec<u8>, transitions: &[ThermoTransition]) {
        for t in transitions {
            u16(out, &t.transition_time);
            for setpoint in [t.heat_setpoint, t.cool_setpoint].iter().flatten() {
                i16(out, setpoint);
            }
        }
    }

    pub(super) fn tuya_datapoint_values(out: &mut Vec<u8>, values: &[TuyaDatapointValue]) {
        for v in values {
            out.push(v.dp);
            out.push(v.datatype);
            let data = &v.data[..v.data.len().min(usize::from(u16::MAX))];
            out.extend_from_slice(&u16::try_from(data.len()).unwrap_or(u16::MAX).to_be_bytes());
            out.extend_from_slice(data);
        }
    }
}

#[cfg(test)]
impl serde::Serialize for ExtensionFieldSet {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut out = vec![];
        put::extension_field_sets(&mut out, std::slice::from_ref(self));
        serde_json::json!({"clstId": self.cluster_id, "len": out[2], "extField": self.values})
            .serialize(s)
    }
}

#[cfg(test)]
fn ser_ieee<S: serde::Serializer>(v: &u64, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&format!("{v:#018x}"))
}

#[cfg(test)]
#[expect(clippy::ref_option, reason = "serde's serialize_with signature")]
fn ser_opt_ieee<S: serde::Serializer>(v: &Option<u64>, s: S) -> Result<S::Ok, S::Error> {
    match v {
        Some(v) => ser_ieee(v, s),
        None => s.serialize_none(),
    }
}

/// `(cluster, command, typed encoding, parameters as JSON, response)`
#[cfg(test)]
type Sample = (
    &'static str,
    &'static str,
    Vec<u8>,
    serde_json::Value,
    Option<u8>,
);

#[cfg(test)]
fn sample<C: ClusterCommand + serde::Serialize>(c: C) -> Sample {
    let json = serde_json::to_value(&c).expect("serialisable");
    (C::CLUSTER, C::NAME, c.payload(), json, C::response())
}

include!(concat!(env!("OUT_DIR"), "/zcl_commands.rs"));

impl ss_ias_zone::EnrollRsp {
    /// The zone ID herdsman gives every zone it enrolls.
    pub const ZONE_ID: u8 = 23;

    /// herdsman's enrollment: success, zone [`Self::ZONE_ID`] (the interview, the answer to a
    /// `zoneEnrollReq`, herdsman-converters' `ensureLumiIasEnrollment`).
    #[must_use]
    pub fn accept() -> Self {
        Self {
            enrollrspcode: 0,
            zoneid: Self::ZONE_ID,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value as Json, json};

    use super::*;
    use crate::zcl::{encode_command, lookup_command};

    fn same_as_table<C: ClusterCommand + serde::Serialize>(c: C) -> Vec<u8> {
        let (cluster, name, typed, params, _) = sample(c);
        let (_, _, table) = encode_command(cluster, name, &params).expect("table encoding");
        assert_eq!(typed, table, "{cluster}.{name} {params}");
        typed
    }

    /// Every generated command with default values encodes like the table encoder (where the
    /// table encoder accepts the defaults: some restrictions reject zeros), and has the table's
    /// `response` (`WithResponse` exactly for the commands that list one).
    #[test]
    fn every_command_encodes_like_the_table() {
        let (mut compared, mut total) = (0, 0);
        for (cluster, name, typed, params, response) in samples() {
            total += 1;
            let (_, command) = lookup_command(cluster, json!(name)).expect("in the table");
            assert_eq!(response, command.response, "{cluster}.{name} response");
            let params = match params {
                Json::Null => json!({}),
                p => p,
            };
            if let Ok((_, _, table)) = encode_command(cluster, name, &params) {
                assert_eq!(typed, table, "{cluster}.{name} {params}");
                compared += 1;
            }
        }
        assert!(total > 250, "{total} commands");
        assert!(
            compared * 10 > total * 9,
            "only {compared} of {total} compared"
        );
    }

    #[test]
    fn with_response_only_for_commands_with_a_response() {
        // herdsman genScenes `store` → `storeRsp` (0x04); genOnOff `toggle` has none
        assert_eq!(<gen_scenes::Store as WithResponse>::RESPONSE, 0x04);
        assert_eq!(gen_scenes::Store::response(), Some(0x04));
        assert_eq!(gen_on_off::Toggle::response(), None);
    }

    #[test]
    fn values_encode_like_the_table() {
        assert_eq!(
            same_as_table(gen_level_ctrl::MoveToLevel {
                level: 200,
                transtime: 0x1234,
                options_mask: Some(0),
                options_override: Some(0),
            }),
            [200, 0x34, 0x12, 0, 0]
        );
        same_as_table(gen_scenes::Add {
            groupid: 7,
            sceneid: 2,
            transtime: 10,
            scenename: "evening".into(),
            extensionfieldsets: vec![
                ExtensionFieldSet {
                    cluster_id: 6,
                    values: vec![1],
                },
                ExtensionFieldSet {
                    cluster_id: 768,
                    values: vec![0x1234, 0x5678, 0, 9],
                },
            ],
        });
        same_as_table(hvac_thermostat::SetWeeklySchedule {
            numoftrans: 2,
            dayofweek: 0x02,
            mode: 1,
            transitions: vec![
                ThermoTransition {
                    transition_time: 0,
                    heat_setpoint: Some(2000),
                    cool_setpoint: None,
                },
                ThermoTransition {
                    transition_time: 480,
                    heat_setpoint: Some(-250),
                    cool_setpoint: None,
                },
            ],
        });
        same_as_table(gen_ota::QueryNextImageRequest {
            field_control: 1,
            manufacturer_code: 0x1037,
            image_type: 3,
            file_version: 0x0102_0304,
            hardware_version: Some(9),
        });
        same_as_table(gen_on_off::OnWithTimedOff {
            ctrlbits: 0,
            ontime: 50,
            offwaittime: 20,
        });
    }
}
