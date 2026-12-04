//! SWV cyclic irrigation (herdsman `sonoffExtend.cyclicTimedIrrigation` /
//! `cyclicQuantitativeIrrigation`): the program is a 10 byte CHAR_STR attribute (0x5008 timed,
//! 0x5009 quantitative) holding the count, the total, the amount (seconds or liters) and the
//! interval, big endian.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::{
    Action, Extend, GetImpl, Payload, REPORT, SetImpl, SetResult, ToZigbee, ZclAction,
};
use crate::js;
use crate::protocol::zcl::dt;

use super::super::CLUSTER;

/// What one of the two programs measures each irrigation in.
#[derive(Clone, Copy)]
pub enum Cyclic {
    Timed,
    Quantitative,
}

impl Cyclic {
    fn key(self) -> &'static str {
        match self {
            Self::Timed => "cyclic_timed_irrigation",
            Self::Quantitative => "cyclic_quantitative_irrigation",
        }
    }

    /// The attribute ID as reports carry it (the eWeLink cluster doesn't name it).
    fn attribute(self) -> &'static str {
        match self {
            Self::Timed => "20488",
            Self::Quantitative => "20489",
        }
    }

    fn amount(self) -> &'static str {
        match self {
            Self::Timed => "irrigation_duration",
            Self::Quantitative => "irrigation_capacity",
        }
    }

    fn expose(self) -> Expose {
        let (description, amount) = match self {
            Self::Timed => (
                "Smart water valve cycle timing irrigation",
                Expose::numeric("irrigation_duration", access::STATE_SET)
                    .with_description("Single irrigation duration")
                    .with_unit("seconds")
                    .with_value_min(json!(0))
                    .with_value_max(json!(86400)),
            ),
            Self::Quantitative => (
                "Smart water valve circulating quantitative irrigation",
                Expose::numeric("irrigation_capacity", access::STATE_SET)
                    .with_description("Single irrigation capacity")
                    .with_unit("liter")
                    .with_value_min(json!(0))
                    .with_value_max(json!(6500)),
            ),
        };
        Expose::composite(self.key(), self.key(), access::ALL)
            .with_description(description)
            .with_feature(
                Expose::numeric("current_count", access::STATE)
                    .with_description("Number of times it has been executed")
                    .with_unit("times"),
            )
            .with_feature(
                Expose::numeric("total_number", access::STATE_SET)
                    .with_description("Total times of circulating irrigation")
                    .with_unit("times")
                    .with_value_min(json!(0))
                    .with_value_max(json!(100)),
            )
            .with_feature(amount)
            .with_feature(
                Expose::numeric("irrigation_interval", access::STATE_SET)
                    .with_description("Time interval between two adjacent irrigation")
                    .with_unit("seconds")
                    .with_value_min(json!(0))
                    .with_value_max(json!(86400)),
            )
    }
}

/// The program from the raw frame: herdsman reads it at a fixed offset (a frame without
/// manufacturer code, one attribute), so a frame that is too short publishes nothing.
fn parse(kind: Cyclic, frame: &[u8]) -> Option<Json> {
    const START: usize = 7;
    let be32 = |at: usize| {
        frame
            .get(START + at..START + at + 4)
            .and_then(|b| <[u8; 4]>::try_from(b).ok())
            .map(u32::from_be_bytes)
    };
    let fields = [
        ("current_count", u32::from(*frame.get(START)?)),
        ("total_number", u32::from(*frame.get(START + 1)?)),
        (kind.amount(), be32(2)?),
        ("irrigation_interval", be32(6)?),
    ];
    Some(Json::Object(
        fields
            .into_iter()
            .map(|(k, v)| (k.to_string(), json!(v)))
            .collect(),
    ))
}

/// The written value: length, 0, total, amount, interval (`value[x] & 0xff`, `>> 24` ...).
fn encode(kind: Cyclic, value: &Json) -> Vec<u8> {
    let int = |k: &str| js::to_int32(value.get(k).map_or(f64::NAN, js::number));
    let mut p = vec![0x0a, 0x00, int("total_number").to_be_bytes()[3]];
    p.extend_from_slice(&int(kind.amount()).to_be_bytes());
    p.extend_from_slice(&int("irrigation_interval").to_be_bytes());
    p
}

/// `sonoffExtend.cyclicTimedIrrigation()` / `cyclicQuantitativeIrrigation()`
pub fn cyclic_irrigation(kind: Cyclic) -> Extend {
    let from_zigbee = fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(move |msg, _| {
            if !msg.data.contains_key(kind.attribute()) {
                return None;
            }
            let program = parse(kind, msg.frame()?)?;
            Some(Payload::from_iter([(kind.key().to_string(), program)]))
        }),
    );
    let read = move || Action::Zcl(ZclAction::read(CLUSTER, [kind.attribute()]));
    let to_zigbee = ToZigbee {
        endpoints: None,
        keys: vec![kind.key().into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(move |key, value, _| {
            let bytes = json!(encode(kind, value));
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::write(
                    CLUSTER,
                    vec![(kind.attribute().into(), Some(dt::CHAR_STR), bytes)],
                ))],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(move |_, _| Ok(vec![read()])))),
    };
    Extend {
        exposes: vec![kind.expose()],
        from_zigbee: vec![from_zigbee],
        to_zigbee: vec![to_zigbee],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_herdsman_example_frame() {
        // the comment in herdsman: raw data 082b0a0850420a0101000000ef00000064
        let frame = [
            0x08, 0x2b, 0x0a, 0x08, 0x50, 0x42, 0x0a, 0x01, 0x01, 0x00, 0x00, 0x00, 0xef, 0x00,
            0x00, 0x00, 0x64,
        ];
        assert_eq!(
            parse(Cyclic::Timed, &frame),
            Some(json!({"current_count": 1, "total_number": 1,
                        "irrigation_duration": 239, "irrigation_interval": 100}))
        );
        assert_eq!(parse(Cyclic::Timed, &frame[..12]), None);
    }

    #[test]
    fn encodes_like_herdsman() {
        let v =
            json!({"total_number": 3, "irrigation_capacity": 70000, "irrigation_interval": 600});
        assert_eq!(
            encode(Cyclic::Quantitative, &v),
            [0x0a, 0, 3, 0, 0x01, 0x11, 0x70, 0, 0, 0x02, 0x58]
        );
        // missing fields are 0, like `undefined & 0xff`
        assert_eq!(
            encode(Cyclic::Timed, &json!({})),
            [0x0a, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
    }
}
