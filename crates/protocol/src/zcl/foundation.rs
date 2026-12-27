//! Global (profile wide) commands by name with herdsman's payloads (`Zcl.Foundation`), for raw
//! frames: the attribute records herdsman takes (`[{attrId, dataType, attrData}]`, ...).

use anyhow::{Result, anyhow, bail};
use serde_json::Value as Json;

use super::frame::{
    cmd, encode_configure_reporting, encode_read, encode_read_reporting_config, encode_write,
};
use super::structured::{Indicator, Selector, encode_write_structured};

/// A global command herdsman's raw frames can carry here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Foundation {
    pub name: &'static str,
    pub id: u8,
    /// The global command the device answers with (herdsman `response`)
    pub response: Option<u8>,
}

/// The supported subset of herdsman's `Zcl.Foundation`.
const FOUNDATION: [Foundation; 7] = [
    Foundation {
        name: "read",
        id: cmd::READ,
        response: Some(cmd::READ_RSP),
    },
    Foundation {
        name: "write",
        id: cmd::WRITE,
        response: Some(cmd::WRITE_RSP),
    },
    Foundation {
        name: "writeUndiv",
        id: 0x03,
        response: None,
    },
    Foundation {
        name: "writeNoRsp",
        id: cmd::WRITE_NO_RSP,
        response: None,
    },
    Foundation {
        name: "configReport",
        id: cmd::CONFIGURE_REPORTING,
        response: Some(cmd::CONFIGURE_REPORTING_RSP),
    },
    Foundation {
        name: "readReportConfig",
        id: cmd::READ_REPORTING_CONFIG,
        response: Some(cmd::READ_REPORTING_CONFIG_RSP),
    },
    Foundation {
        name: "writeStructured",
        id: cmd::WRITE_STRUCTURED,
        response: Some(cmd::WRITE_STRUCTURED_RSP),
    },
];

/// The global command `key` (a name or an ID) and its encoded payload, an array of herdsman's
/// records.
pub fn encode_foundation(key: &Json, payload: &Json) -> Result<(Foundation, Vec<u8>)> {
    let command = FOUNDATION
        .iter()
        .find(|f| match key {
            Json::String(name) => f.name == name,
            Json::Number(n) => n.as_u64() == Some(u64::from(f.id)),
            _ => false,
        })
        .copied()
        .ok_or_else(|| {
            let key = key.as_str().map_or_else(|| key.to_string(), String::from);
            anyhow!("Global command '{key}' is not supported")
        })?;
    let records = payload
        .as_array()
        .ok_or_else(|| anyhow!("payload of '{}' must be an array", command.name))?;
    let field = |r: &Json, name: &str| -> Result<u64> {
        r.get(name)
            .and_then(Json::as_u64)
            .ok_or_else(|| anyhow!("'{}' record without '{name}': {r}", command.name))
    };
    let u16_field = |r: &Json, name: &str| -> Result<u16> { Ok(u16::try_from(field(r, name)?)?) };
    let u8_field = |r: &Json, name: &str| -> Result<u8> { Ok(u8::try_from(field(r, name)?)?) };
    let payload = match command.id {
        cmd::READ => {
            let ids = records
                .iter()
                .map(|r| u16_field(r, "attrId"))
                .collect::<Result<Vec<_>>>()?;
            encode_read(&ids)
        }
        cmd::READ_REPORTING_CONFIG => {
            let records = records
                .iter()
                .map(|r| Ok((u8_field(r, "direction")?, u16_field(r, "attrId")?)))
                .collect::<Result<Vec<_>>>()?;
            encode_read_reporting_config(&records)
        }
        cmd::CONFIGURE_REPORTING => {
            let mut out = vec![];
            for r in records {
                if u8_field(r, "direction")? != 0 {
                    bail!("only reported attributes (direction 0) can be configured");
                }
                out.extend(encode_configure_reporting(
                    u16_field(r, "attrId")?,
                    u8_field(r, "dataType")?,
                    u16_field(r, "minRepIntval")?,
                    u16_field(r, "maxRepIntval")?,
                    r.get("repChange").unwrap_or(&Json::Null),
                )?);
            }
            out
        }
        cmd::WRITE_STRUCTURED => {
            let selectors = records.iter().map(selector).collect::<Result<Vec<_>>>()?;
            let records = (records.iter().zip(&selectors))
                .map(|(r, selector)| {
                    let value = r.get("elementData").unwrap_or(&Json::Null);
                    let data_type = match r.get("dataType") {
                        None | Some(Json::Null) => None,
                        Some(_) => Some(u8_field(r, "dataType")?),
                    };
                    Ok((u16_field(r, "attrId")?, selector.as_ref(), data_type, value))
                })
                .collect::<Result<Vec<_>>>()?;
            encode_write_structured(&records)?
        }
        // write, writeUndiv, writeNoRsp
        _ => {
            let records = records
                .iter()
                .map(|r| {
                    let value = r.get("attrData").cloned().unwrap_or(Json::Null);
                    Ok((
                        u16_field(r, "attrId")?,
                        Some(u8_field(r, "dataType")?),
                        value,
                    ))
                })
                .collect::<Result<Vec<_>>>()?;
            encode_write(&records)?
        }
    };
    Ok((command, payload))
}

/// herdsman's `{indicatorType, indexes}` of a structured record (`{}`: the whole attribute).
fn selector(record: &Json) -> Result<Option<Selector>> {
    // `writeStructuredSelector(null)` writes nothing
    let selector = match record.get("selector") {
        None | Some(Json::Null) => return Ok(None),
        Some(selector) => selector,
    };
    let indicator = match selector.get("indicatorType").and_then(Json::as_u64) {
        None | Some(0) => Indicator::Whole,
        Some(0x10) => Indicator::Add,
        Some(0x20) => Indicator::Remove,
        Some(other) => bail!("unknown structured indicator type {other}"),
    };
    let indexes = match selector.get("indexes") {
        None | Some(Json::Null) => vec![],
        Some(indexes) => serde_json::from_value(indexes.clone())
            .map_err(|_| anyhow!("structured selector indexes must be numbers: {indexes}"))?,
    };
    Ok(Some(Selector { indicator, indexes }))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn records_like_herdsman_foundation() {
        let (read, payload) =
            encode_foundation(&json!("read"), &json!([{"attrId": 0}, {"attrId": 0x4000}])).unwrap();
        assert_eq!((read.id, read.response), (0x00, Some(0x01)));
        assert_eq!(payload, [0x00, 0x00, 0x00, 0x40]);
        // genOnOff onTime (uint16) = 600
        let (write, payload) = encode_foundation(
            &json!(2),
            &json!([{"attrId": 0x4001, "dataType": 0x21, "attrData": 600}]),
        )
        .unwrap();
        assert_eq!(write.name, "write");
        assert_eq!(payload, [0x01, 0x40, 0x21, 0x58, 0x02]);
        let (_, payload) = encode_foundation(
            &json!("configReport"),
            &json!([{"direction": 0, "attrId": 0, "dataType": 0x10, "minRepIntval": 0, "maxRepIntval": 3600, "repChange": 0}]),
        )
        .unwrap();
        assert_eq!(payload, [0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x10, 0x0e]);
        // herdsman `writeStructured`: the length of element 0 of an array
        let (structured, payload) = encode_foundation(
            &json!("writeStructured"),
            &json!([{"attrId": 1, "selector": {"indicatorType": 0, "indexes": [0]}, "dataType": 0x21, "elementData": 2}]),
        )
        .unwrap();
        assert_eq!((structured.id, structured.response), (0x0f, Some(0x10)));
        assert_eq!(payload, [1, 0, 1, 0, 0, 0x21, 2, 0]);
        assert_eq!(
            encode_foundation(&json!("discover"), &json!({}))
                .unwrap_err()
                .to_string(),
            "Global command 'discover' is not supported"
        );
    }
}
