//! Names to IDs and parameters to bytes, with the device's custom clusters: herdsman's
//! `Endpoint.read` / `write` / `zclCommand` before the frame goes out.

use anyhow::{Result, anyhow};
use serde_json::Value as Json;

use devices::ZclCommand;
use protocol::zcl::Clusters;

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

/// One attribute of a write: `(id, data type, value)`.
pub(super) type WriteRecord = (u16, u8, Json);

/// The records of a write and its manufacturer code (like [`resolve_read`]).
pub(super) fn resolve_write(
    clusters: &Clusters<'_>,
    cluster: u16,
    attributes: &[(String, Option<u8>, Json)],
    manufacturer_code: Option<u16>,
) -> Result<(Vec<WriteRecord>, Option<u16>)> {
    let mut attribute_manufacturer = None;
    let attrs = attributes
        .iter()
        .map(|(name, dt, value)| {
            let (id, known_type, manuf) = clusters
                .resolve_attribute(cluster, name)
                .ok_or_else(|| anyhow!("unknown attribute '{name}'"))?;
            attribute_manufacturer = attribute_manufacturer.or(manuf);
            let dt = dt
                .or(known_type)
                .ok_or_else(|| anyhow!("data type of attribute '{name}' unknown"))?;
            Ok((id, dt, value.clone()))
        })
        .collect::<Result<Vec<_>>>()?;
    let manufacturer_code =
        clusters.request_manufacturer(cluster, manufacturer_code.or(attribute_manufacturer));
    Ok((attrs, manufacturer_code))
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
    use devices::{CommandKey, CustomCluster};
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
        let (_, code) = resolve_write(&clusters, 0xfcc0, &write, None).unwrap();
        assert_eq!(code, Some(0x115f));

        // a standard cluster of a device without custom clusters has none
        let none = Clusters::new(&[]);
        let (_, code) = resolve_read(&none, 0x0006, &["onOff".into()], None).unwrap();
        assert_eq!(code, None);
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
