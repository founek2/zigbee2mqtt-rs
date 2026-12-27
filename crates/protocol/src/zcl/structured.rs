//! Write Attributes Structured (global command 0x0f): herdsman's `endpoint.writeStructured`
//! records `{attrId, selector, dataType, elementData}`.

use anyhow::Result;
use serde_json::Value as Json;

use super::types::write_typed;

/// herdsman `StructuredIndicatorType`: what a record with indexes does.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Indicator {
    /// The element the indexes select is written (herdsman `Whole`, 0x00)
    #[default]
    Whole,
    /// The value is added to the set or bag the indexes select (`WriteAdd`, 0x10)
    Add,
    /// The value is removed from it (`WriteRemove`, 0x20)
    Remove,
}

impl Indicator {
    /// The indicator in the selector byte (herdsman's `StructuredIndicatorType`)
    pub fn id(self) -> u8 {
        match self {
            Self::Whole => 0x00,
            Self::Add => 0x10,
            Self::Remove => 0x20,
        }
    }
}

/// herdsman `StructuredSelector`: which part of the attribute a record writes; no indexes is
/// the whole attribute.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selector {
    pub indicator: Indicator,
    pub indexes: Vec<u16>,
}

/// The payload of a Write Attributes Structured: per record the attribute ID, the selector
/// (herdsman's indicator byte, the number of indexes plus the indicator type, then the indexes),
/// the data type and the value. No selector (herdsman's `null`) writes none; no data type is
/// herdsman's `undefined` ([`write_typed`]): Livolo's cover commands.
pub fn encode_write_structured(
    records: &[(u16, Option<&Selector>, Option<u8>, &Json)],
) -> Result<Vec<u8>> {
    let mut out = vec![];
    for (attribute, selector, data_type, value) in records {
        out.extend_from_slice(&attribute.to_le_bytes());
        if let Some(selector) = selector {
            out.push(u8::try_from(selector.indexes.len())? + selector.indicator.id());
            for index in &selector.indexes {
                out.extend_from_slice(&index.to_le_bytes());
            }
        }
        write_typed(&mut out, *data_type, value)?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::zcl::dt;

    fn selector(indicator: Indicator, indexes: &[u16]) -> Selector {
        Selector {
            indicator,
            indexes: indexes.to_vec(),
        }
    }

    /// The payloads (after the frame header `[16, 7, 15]`) of herdsman's `Zcl.Frame.create(..,
    /// "writeStructured", ..)`.
    #[test]
    fn records_are_encoded_as_herdsman_does() {
        let whole = Selector::default();
        // Ubisys InputConfigurations: an array of data8
        let value = json!({"elementType": dt::DATA8, "elements": [0, 0, 0x40, 0]});
        assert_eq!(
            encode_write_structured(&[(0, Some(&whole), Some(dt::ARRAY), &value)]).unwrap(),
            [0, 0, 0, 72, 8, 4, 0, 0, 0, 64, 0]
        );
        // the length of the InputActions array (its element 0)
        let first = selector(Indicator::Whole, &[0]);
        assert_eq!(
            encode_write_structured(&[(1, Some(&first), Some(dt::UINT16), &json!(2))]).unwrap(),
            [1, 0, 1, 0, 0, 33, 2, 0]
        );
        // two input actions in one frame
        let (one, two) = (
            selector(Indicator::Whole, &[1]),
            selector(Indicator::Whole, &[2]),
        );
        let (a, b) = (json!([0, 13, 1, 6, 0, 2]), json!([1, 13, 2, 6, 0, 2]));
        assert_eq!(
            encode_write_structured(&[
                (1, Some(&one), Some(dt::OCTET_STR), &a),
                (1, Some(&two), Some(dt::OCTET_STR), &b)
            ])
            .unwrap(),
            [
                1, 0, 1, 1, 0, 65, 6, 0, 13, 1, 6, 0, 2, 1, 0, 1, 2, 0, 65, 6, 1, 13, 2, 6, 0, 2
            ]
        );
        // LD6 OutputConfigurations: an array of octet strings
        let value = json!({"elementType": dt::OCTET_STR, "elements": [[0x11, 0xff, 1, 2, 3, 4]]});
        assert_eq!(
            encode_write_structured(&[(0x10, Some(&whole), Some(dt::ARRAY), &value)]).unwrap(),
            [16, 0, 0, 72, 65, 1, 0, 6, 17, 255, 1, 2, 3, 4]
        );
        // the indicator byte counts the indexes and adds the indicator type
        let add = selector(Indicator::Add, &[3, 4]);
        assert_eq!(
            encode_write_structured(&[(5, Some(&add), Some(dt::UINT8), &json!(9))]).unwrap(),
            [5, 0, 18, 3, 0, 4, 0, 32, 9]
        );
        // Livolo's cover: `{attrId: 0, selector: null, elementData: [..]}`, no data type
        let open = json!([4, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            encode_write_structured(&[(0, None, None, &open)]).unwrap(),
            [0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0]
        );
    }
}
