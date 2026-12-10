//! Reads with a check or a result, and reporting scaled by cached divisors, lowered to
//! [`ReadThen`]s and computed steps.

use anyhow::anyhow;
use serde_json::{Value as Json, json};

use super::device_step;
use crate::{Action, Payload, ReadThen, SetResult, ZclAction};

/// [`Action::ExpectRead`]: the read, then `error` unless the device answered `attribute` =
/// `value`. Device only.
pub(super) fn expect_read(
    action: &Action,
    read: &ZclAction,
    attribute: &str,
    value: &Json,
    error: &str,
) -> Action {
    let (read, attribute, value, error) = (
        read.clone(),
        attribute.to_owned(),
        value.clone(),
        error.to_owned(),
    );
    device_step(action, move |_| {
        let (attribute, value, error) = (attribute.clone(), value.clone(), error.clone());
        let check = ReadThen::with_cx(Some(read.clone()), move |cx| {
            if cx.values.get(&attribute) != Some(&value) {
                return Err(anyhow!("{error}"));
            }
            Ok(SetResult::default())
        });
        vec![check.into()]
    })
}

/// [`Action::ReadResult`]: the read, then the values logged and published as `state_property`.
/// A group's read (to the group, answering nothing) has nothing to publish.
pub(super) fn read_result(read: &ZclAction, state_property: Option<&str>) -> Action {
    let cluster = read.target().0.to_owned();
    let property = state_property.map(str::to_owned);
    let then = ReadThen::with_cx(Some(read.clone()), move |cx| {
        if cx.group.is_some() {
            return Ok(SetResult::default());
        }
        let values = Json::Object(cx.values.clone());
        tracing::info!("Read result of '{cluster}': {values}");
        let Some(property) = &property else {
            return Ok(SetResult::default());
        };
        Ok(Action::PublishState(Payload::from_iter([(property.clone(), values)])).into())
    });
    then.into()
}

/// [`Action::ScaledReporting`]: the reporting configured with its reportable change scaled by
/// the divisor / multiplier attributes cached for the cluster (of its endpoint, if it names
/// one). Device only.
pub(super) fn scaled_reporting(
    action: &Action,
    divisor: &str,
    multiplier: &str,
    report: &ZclAction,
) -> Action {
    let (divisor, multiplier, report) = (divisor.to_owned(), multiplier.to_owned(), report.clone());
    device_step(action, move |cx| {
        let ZclAction::ConfigureReporting {
            endpoint,
            cluster,
            attribute,
            min,
            max,
            change,
        } = &report
        else {
            return vec![Action::Fail(
                "scaled reporting needs a configure reporting action".into(),
            )];
        };
        let cached = |attr: &str| {
            (cx.meta.device.endpoints.values())
                .filter(|e| endpoint.is_none_or(|ep| e.ep_id == ep))
                .find_map(|e| e.cached_attribute(cluster, attr))
                .and_then(Json::as_f64)
                .ok_or_else(|| format!("{cluster}/{attr} unknown, read it first"))
        };
        let (divisor, multiplier) = match (cached(&divisor), cached(&multiplier)) {
            (Ok(d), Ok(m)) => (d, m),
            (Err(e), _) | (_, Err(e)) => return vec![Action::Fail(e)],
        };
        vec![Action::Zcl(ZclAction::ConfigureReporting {
            endpoint: *endpoint,
            cluster: cluster.clone(),
            attribute: attribute.clone(),
            min: *min,
            max: *max,
            change: scaled_change(change, divisor, multiplier),
        })]
    })
}

/// [`Action::ReadInBatches`]: four attributes at a time; a batch that doesn't answer them all
/// is read again attribute by attribute, failures only logged. Device only.
pub(super) fn read_in_batches(
    action: &Action,
    endpoint: Option<u8>,
    cluster: &str,
    attributes: &[String],
) -> Action {
    let read = {
        let cluster = cluster.to_owned();
        move |attributes: &[String]| {
            ZclAction::read(&cluster, attributes.iter().cloned()).endpoint(endpoint)
        }
    };
    let steps: Vec<Action> = (attributes.chunks(4))
        .map(|batch| {
            let count = batch.len();
            let all = ReadThen::with_cx(Some(read(batch)), move |cx| {
                if cx.values.len() != count {
                    return Err(anyhow!("not all attributes read"));
                }
                Ok(SetResult::default())
            });
            let singles = batch.iter().map(|attribute| {
                single_read(read(std::slice::from_ref(attribute)), cluster, attribute)
            });
            Action::Try {
                actions: vec![all.into()],
                fallback: singles.collect(),
            }
        })
        .collect();
    device_step(action, move |_| steps.clone())
}

/// A read of one attribute of a batch read again; a failure is logged.
fn single_read(read: ZclAction, cluster: &str, attribute: &str) -> Action {
    let (cluster, attribute) = (cluster.to_owned(), attribute.to_owned());
    let then = ReadThen::with_cx(Some(read), move |cx| {
        if cx.values.len() != 1 {
            let e = cx.error.unwrap_or("not read");
            tracing::error!("Failed to read cluster {cluster} attribute {attribute}: {e}");
        }
        Ok(SetResult::default())
    });
    then.optional().into()
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the reportable change is sent as an integer of the attribute type"
)]
fn scaled_change(change: &Json, divisor: f64, multiplier: f64) -> Json {
    match change.as_f64() {
        Some(c) if multiplier != 0.0 => json!((c * divisor / multiplier).trunc() as i64),
        _ => change.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reporting_change_is_scaled_by_divisor_and_multiplier() {
        // 5 W with acPowerDivisor 10 / multiplier 1 -> 50 raw units
        assert_eq!(scaled_change(&json!(5.0), 10.0, 1.0), json!(50));
        // 0.1 kWh with divisor 1000 -> 100
        assert_eq!(scaled_change(&json!(0.1), 1000.0, 1.0), json!(100));
        // 0.05 A with divisor 1 -> truncated to 0
        assert_eq!(scaled_change(&json!(0.05), 1.0, 1.0), json!(0));
        assert_eq!(scaled_change(&json!(5), 10.0, 0.0), json!(5));
    }
}
