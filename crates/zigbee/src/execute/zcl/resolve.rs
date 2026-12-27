//! Names to IDs and parameters to bytes, with the device's custom clusters: herdsman's
//! `Endpoint.read` / `write` / `zclCommand` before the frame goes out.

use anyhow::{Result, anyhow, bail};
use serde_json::Value as Json;

use devices::{ReportingItem, ZclCommand, ZclOptions};
use protocol::zcl::{Clusters, cmd};

/// The attribute IDs of a read and its manufacturer code: given, that of a manufacturer
/// specific attribute, or the cluster's (herdsman's `getOptionsWithDefaults(..,
/// cluster.manufacturerCode)`).
pub(super) fn resolve_read(
    clusters: &Clusters<'_>,
    cluster: u16,
    attributes: &[String],
    manufacturer_code: Option<u16>,
) -> Result<(Vec<u16>, Option<u16>)> {
    let resolved = attributes
        .iter()
        .map(|a| {
            if let Some(rules) = clusters.attribute_rules(cluster, a) {
                rules.process_pre_read()?;
            }
            clusters
                .resolve_attribute(cluster, a)
                .ok_or_else(|| anyhow!("unknown attribute '{a}'"))
        })
        .collect::<Result<Vec<_>>>()?;
    let manufacturer_code = clusters.request_manufacturer(
        cluster,
        manufacturer_code.or_else(|| resolved.iter().find_map(|r| r.2)),
    );
    Ok((resolved.iter().map(|r| r.0).collect(), manufacturer_code))
}

/// One attribute of a write: `(id, data type, value)`; no data type is herdsman's `undefined`
/// (an attribute given by number without one).
pub(super) type WriteRecord = (u16, Option<u8>, Json);

/// The global commands sending attribute records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RecordCommand {
    /// herdsman's `Endpoint.write`: an attribute given by name is checked as
    /// `processAttributeWrite` does (writable, within its restrictions; `null` is its default)
    Write,
    /// [`Self::Write`] with `{writeUndiv: true}`, which has no response in herdsman
    WriteUndivided,
    /// herdsman's `Endpoint.report`, which checks nothing
    Report,
}

impl RecordCommand {
    /// The command of a write with herdsman's `options`.
    pub(super) fn write(options: &ZclOptions) -> Self {
        if options.write_undivided {
            Self::WriteUndivided
        } else {
            Self::Write
        }
    }

    pub(super) fn id(self) -> u8 {
        match self {
            Self::Write => cmd::WRITE,
            Self::WriteUndivided => cmd::WRITE_UNDIVIDED,
            Self::Report => cmd::REPORT,
        }
    }
}

/// The records of a write or a report and its manufacturer code (like [`resolve_read`]); an
/// attribute given by number is sent as it is, without a type as herdsman's `undefined`.
pub(super) fn resolve_records(
    clusters: &Clusters<'_>,
    cluster: u16,
    attributes: &[(String, Option<u8>, Json)],
    manufacturer_code: Option<u16>,
    command: RecordCommand,
) -> Result<(Vec<WriteRecord>, Option<u16>)> {
    let mut attribute_manufacturer = None;
    let attrs = attributes
        .iter()
        .map(|(name, dt, value)| {
            let (id, known_type, manuf) = clusters
                .resolve_attribute(cluster, name)
                .ok_or_else(|| anyhow!("unknown attribute '{name}'"))?;
            attribute_manufacturer = attribute_manufacturer.or(manuf);
            let dt = dt.or(known_type);
            let value = match clusters.attribute_rules(cluster, name) {
                Some(rules) if command != RecordCommand::Report => rules.process_write(value)?,
                _ => value.clone(),
            };
            Ok((id, dt, value))
        })
        .collect::<Result<Vec<_>>>()?;
    let manufacturer_code =
        clusters.request_manufacturer(cluster, manufacturer_code.or(attribute_manufacturer));
    Ok((attrs, manufacturer_code))
}

/// One record of a configure reporting: the attribute's ID and data type.
pub(super) type ReportingRecordId = (u16, u8);

/// The records of a configure reporting and its manufacturer code, as herdsman's
/// `Endpoint.configureReporting` resolves them: the code is that of each attribute's manufacturer
/// specific attribute, else the one given, else the cluster's (`ensureManufacturerCodeIsUniqueAndGet`,
/// which refuses items that disagree); an attribute given as `{ID, type}` takes the latter.
pub(super) fn resolve_reporting(
    clusters: &Clusters<'_>,
    cluster: u16,
    cluster_name: &str,
    items: &[ReportingItem],
    manufacturer_code: Option<u16>,
) -> Result<(Vec<ReportingRecordId>, Option<u16>)> {
    let fallback = clusters.request_manufacturer(cluster, manufacturer_code);
    let invalid = |a: &str| anyhow!("Invalid attribute '{a}' for cluster '{cluster_name}'");
    let mut code = None;
    let mut records = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let a = &item.attribute;
        let resolved = clusters.resolve_attribute(cluster, a);
        let item_code = match (item.data_type, resolved) {
            (None, Some((_, _, Some(attribute_code)))) => Some(attribute_code),
            _ => fallback,
        };
        if i > 0 && code != item_code {
            bail!(
                "Cannot have attributes with different manufacturerCode in single 'configureReporting' call"
            );
        }
        code = item_code;
        let (id, known_type, _) = resolved.ok_or_else(|| invalid(a))?;
        let data_type = (item.data_type.or(known_type)).ok_or_else(|| invalid(a))?;
        records.push((id, data_type));
    }
    Ok((records, code))
}

/// A cluster specific command ready to be sent (herdsman's `zclCommand`).
#[derive(Debug, PartialEq)]
pub(super) struct ResolvedCommand {
    pub id: u8,
    pub payload: Vec<u8>,
    pub manufacturer_code: Option<u16>,
    /// The response command waited for (herdsman `command.response`, unless `disableResponse`).
    pub response: Option<u8>,
    /// The frame's flag: asked for, or herdsman's default `hasResponse`.
    pub disable_default_response: bool,
    /// Whether anything is waited for: the response command, else a default response unless
    /// the frame asks for none.
    pub wait: bool,
}

/// `c` to the cluster `cluster` ([`ZclCommand::encode`] with the device's clusters), with
/// herdsman's defaults of what is waited for.
pub(super) fn resolve_command(
    clusters: &Clusters<'_>,
    cluster: u16,
    c: &ZclCommand,
) -> Result<ResolvedCommand> {
    let (id, payload, response) = c.encode(clusters, cluster)?;
    let disable_default_response = c.disable_default_response || response.is_some();
    let response = response.filter(|_| !c.disable_response);
    Ok(ResolvedCommand {
        id,
        payload,
        manufacturer_code: clusters.request_manufacturer(cluster, c.manufacturer_code),
        response,
        disable_default_response,
        wait: !c.disable_response && (response.is_some() || !disable_default_response),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use devices::{CommandKey, CustomCluster, ReportingItem};
    use protocol::zcl::CustomAttribute;
    use protocol::zcl::dt;

    /// herdsman's `manuSpecificLumi` (lib/lumi.ts): `manufacturerCode` on the cluster only.
    fn lumi() -> CustomCluster {
        CustomCluster::new(
            0xfcc0,
            "manuSpecificLumi",
            &[(0x0009, "mode", dt::UINT8)],
            None,
        )
        .manufacturer(0x115f)
    }

    /// herdsman's `Endpoint.read` / `write`: the attribute's `manufacturerCode`, else the
    /// caller's, else the cluster's (also for attribute IDs the cluster doesn't name).
    #[test]
    fn manufacturer_code_falls_back_to_the_cluster() {
        let custom = [lumi()];
        let clusters = Clusters::new(&custom);
        let read = |attribute: &str, code| {
            resolve_read(&clusters, 0xfcc0, &[attribute.into()], code).unwrap()
        };
        assert_eq!(read("mode", None), (vec![0x0009], Some(0x115f)));
        assert_eq!(read("322", None), (vec![322], Some(0x115f)));
        assert_eq!(read("322", Some(0x1234)), (vec![322], Some(0x1234)));

        let write = vec![("322".to_string(), Some(dt::BOOL), json!(true))];
        let (_, code) =
            resolve_records(&clusters, 0xfcc0, &write, None, RecordCommand::Write).unwrap();
        assert_eq!(code, Some(0x115f));

        // a standard cluster of a device without custom clusters has none
        let none = Clusters::new(&[]);
        let (_, code) = resolve_read(&none, 0x0006, &["onOff".into()], None).unwrap();
        assert_eq!(code, None);
    }

    /// herdsman's `Endpoint.configureReporting`: a manufacturer specific attribute's code wins
    /// over the one given, others (and `{ID, type}`) take the given or the cluster's, and items
    /// that disagree are refused.
    #[test]
    fn reporting_items_share_one_manufacturer_code() {
        let custom = [
            CustomCluster::new(0xfc00, "vendor", &[(0x0001, "a", dt::UINT8)], Some(0x1234)),
            CustomCluster::new(
                0x0101,
                "closuresDoorLock",
                &[(0x4000, "pin", dt::BOOL)],
                None,
            ),
        ];
        let clusters = Clusters::new(&custom);
        let item = |a: &str| ReportingItem::new(a, 0, 3600, json!(1));
        let resolve = |cluster, items: &[ReportingItem], code| {
            resolve_reporting(&clusters, cluster, "cluster", items, code)
        };
        let vendor = resolve(0xfc00, &[item("a")], Some(0x1111)).unwrap();
        assert_eq!(vendor, (vec![(0x0001, dt::UINT8)], Some(0x1234)));
        // Datek 0402946: its custom attributes have no code, the one given is sent
        let lock = resolve(0x0101, &[item("pin"), item("lockState")], Some(0x1337)).unwrap();
        assert_eq!(
            lock,
            (vec![(0x4000, dt::BOOL), (0x0000, dt::ENUM8)], Some(0x1337))
        );
        let by_id = ReportingItem {
            data_type: Some(dt::UINT8),
            ..item("2")
        };
        assert_eq!(
            resolve(0xfc00, &[item("a"), by_id], None)
                .unwrap_err()
                .to_string(),
            "Cannot have attributes with different manufacturerCode in single 'configureReporting' call"
        );
        assert_eq!(
            resolve(0x0101, &[item("nope")], None)
                .unwrap_err()
                .to_string(),
            "Invalid attribute 'nope' for cluster 'cluster'"
        );
    }

    /// herdsman's `Endpoint.write` checks an attribute given by name with
    /// `processAttributeWrite` (its table: `genBasic.modelId` is read only, `hvacThermostat`'s
    /// `localTemperatureCalibration` is -25..25), one given by number not; `report` checks nothing.
    #[test]
    fn writes_by_name_are_checked() {
        let none = Clusters::default();
        let write = |cluster, name: &str, value: Json| {
            let attrs = [(name.to_string(), None, value)];
            resolve_records(&none, cluster, &attrs, None, RecordCommand::Write)
                .map(|(records, _)| records)
        };
        // sunricher.ts `tz.setModel`
        assert_eq!(
            write(0x0000, "modelId", json!("ZG9030A-MW"))
                .unwrap_err()
                .to_string(),
            "Status 'NOT_AUTHORIZED' modelId (5) is not writable"
        );
        // toZigbee.ts `thermostat_local_temperature_calibration`: `Math.round(value * 10)`
        assert_eq!(
            write(0x0201, "localTemperatureCalibration", json!(30))
                .unwrap_err()
                .to_string(),
            "Status 'INVALID_VALUE' localTemperatureCalibration requires max of 25"
        );
        assert_eq!(
            write(0x0201, "localTemperatureCalibration", json!(-25)).unwrap(),
            [(0x0010, Some(dt::INT8), json!(-25))]
        );
        // `null` writes the default
        assert_eq!(
            write(0x0201, "localTemperatureCalibration", Json::Null).unwrap(),
            [(0x0010, Some(dt::INT8), json!(0))]
        );
        let by_id = [("5".to_string(), Some(dt::CHAR_STR), json!("x"))];
        assert!(resolve_records(&none, 0x0000, &by_id, None, RecordCommand::Write).is_ok());
        let model = [("modelId".to_string(), None, json!("x"))];
        assert!(resolve_records(&none, 0x0000, &model, None, RecordCommand::Report).is_ok());

        // custom attributes have their own rules: sonoff.ts TRVZB widens the calibration
        let trvzb = [CustomCluster {
            attributes: vec![CustomAttribute {
                min: Some(-127),
                max: Some(127),
                ..CustomAttribute::new(0x0010, "localTemperatureCalibration", dt::INT8)
                    .writable(None)
            }],
            ..CustomCluster::new(0x0201, "hvacThermostat", &[], None)
        }];
        let attrs = [("localTemperatureCalibration".into(), None, json!(127))];
        assert!(
            resolve_records(
                &Clusters::new(&trvzb),
                0x0201,
                &attrs,
                None,
                RecordCommand::Write
            )
            .is_ok()
        );
    }

    /// herdsman's `Endpoint.read`: `processAttributePreRead` refuses `read: false`.
    #[test]
    fn unreadable_attribute() {
        let none = Clusters::default();
        assert_eq!(
            resolve_read(&none, 0x0024, &["newMobileNode".into()], None)
                .unwrap_err()
                .to_string(),
            "Status 'NOT_AUTHORIZED' newMobileNode (1) is not readable"
        );
        assert!(resolve_read(&none, 0x0024, &["1".into()], None).is_ok());
    }

    /// herdsman `zclCommand`: a command with a response command is sent with
    /// `disableDefaultResponse` and waits for that response; `disableResponse` waits for nothing;
    /// `disableDefaultResponse` on a command without a response leaves nothing to wait for.
    #[test]
    fn what_a_command_waits_for() {
        let clusters = Clusters::default();
        let resolve = |c: &ZclCommand, cluster: &str| {
            let id = clusters.resolve_cluster(cluster).unwrap();
            resolve_command(&clusters, id, c).unwrap()
        };
        // closuresDoorLock getPinCode -> getPinCodeRsp (0x06)
        let get_pin = ZclCommand::named(
            "closuresDoorLock",
            CommandKey::Name("getPinCode".into()),
            json!({"userid": 1}).as_object().unwrap().clone(),
        );
        let r = resolve(&get_pin, "closuresDoorLock");
        assert_eq!(
            (
                r.id,
                r.payload.as_slice(),
                r.response,
                r.disable_default_response,
                r.wait
            ),
            (0x06, &[1, 0][..], Some(0x06), true, true)
        );
        let no_wait = ZclCommand {
            disable_response: true,
            ..get_pin
        };
        let r = resolve(&no_wait, "closuresDoorLock");
        assert_eq!(
            (r.response, r.disable_default_response, r.wait),
            (None, true, false)
        );
        // genOnOff toggle: the default response
        let toggle = ZclCommand::new("genOnOff", 0x02, vec![]);
        let r = resolve(&toggle, "genOnOff");
        assert_eq!(
            (r.response, r.disable_default_response, r.wait),
            (None, false, true)
        );
        let r = resolve(
            &ZclCommand {
                disable_default_response: true,
                ..toggle
            },
            "genOnOff",
        );
        assert_eq!((r.disable_default_response, r.wait), (true, false));
    }
}
