//! `extenderBinaryInput` / `extenderBinaryOutput` / `extenderAnalogInput` /
//! `extenderAnalogOutput`: a `binary` or `numeric` of `presentValue` with one value per endpoint,
//! named and described by the endpoint's attributes.

use serde_json::{Value as Json, json};

use super::units::{APPLICATION_TYPES, BACNET_UNITS};
use super::{Endpoint, Inputs, call, names};
use protocol::js;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Side {
    Input,
    Output,
}

impl Side {
    fn binary_cluster(self) -> &'static str {
        match self {
            Side::Input => "genBinaryInput",
            Side::Output => "genBinaryOutput",
        }
    }

    fn analog_cluster(self) -> &'static str {
        match self {
            Side::Input => "genAnalogInput",
            Side::Output => "genAnalogOutput",
        }
    }

    /// `"Input"` / `"Output"` of the descriptions
    fn title(self) -> &'static str {
        match self {
            Side::Input => "Input",
            Side::Output => "Output",
        }
    }

    fn access(self) -> &'static str {
        match self {
            Side::Input => "STATE_GET",
            Side::Output => "ALL",
        }
    }
}

/// `label ?? name` of a description: the label as JavaScript prints it
fn label_or(label: Option<&Json>, name: &str) -> String {
    label.map_or_else(|| name.to_string(), js::string)
}

/// The `description` attribute: the label, and `{name: label}` for Home Assistant when it isn't
/// empty.
fn label(ep: &Endpoint, cluster: &str) -> (Option<Json>, Json) {
    let label = ep.attribute(cluster, "description").cloned();
    let homeassistant = match &label {
        Some(l) if js::truthy(l) => json!({"name": l}),
        _ => Json::Null,
    };
    (label, homeassistant)
}

pub(super) fn binary(d: &Inputs, eps: &[&Endpoint], side: Side) -> String {
    let cluster = side.binary_cluster();
    let name = format!("binary_{}", side.title().to_lowercase());
    let (mut labels, mut descriptions, mut homeassistants) = (vec![], vec![], vec![]);
    for ep in eps {
        let (label, homeassistant) = label(ep, cluster);
        descriptions.push(json!(format!(
            "Binary {} {} on endpoint {}",
            side.title(),
            label_or(label.as_ref(), &name),
            ep.ep_id
        )));
        labels.push(label.unwrap_or(Json::Null));
        homeassistants.push(homeassistant);
    }
    let mut args = json!({
        "name": name,
        "label": labels,
        "cluster": cluster,
        "attribute": "presentValue",
        "reporting": {"min": "MIN", "max": "MAX", "change": 1},
        "value_on": ["ON", 1],
        "value_off": ["OFF", 0],
        "description": descriptions,
        "access": side.access(),
    });
    if !d.only_first(eps) {
        args["endpoint_name"] = json!(names(eps));
    }
    args["homeassistant"] = json!(homeassistants);
    call("binary", &args)
}

/// The name and unit of an analog endpoint: by the type of `applicationType`, else the unit of
/// `engineeringUnits`.
fn name_and_unit(ep: &Endpoint, cluster: &str, prefix: &str) -> (String, Option<&'static str>) {
    let application = (ep.attribute(cluster, "applicationType")).map(|t| {
        let bits = (js::to_int32(js::number(t)) >> 16) & 0xff;
        usize::try_from(bits)
            .ok()
            .and_then(|b| APPLICATION_TYPES.get(b))
    });
    let (name, unit) = application.flatten().copied().unzip();
    let name = name.map_or_else(
        || format!("analog_{prefix}put"),
        |n| format!("analog_{prefix}_{n}"),
    );
    let unit = unit.flatten().or_else(|| {
        let units = js::number(ep.attribute(cluster, "engineeringUnits")?);
        (BACNET_UNITS.iter())
            .find(|(u, _)| f64::from(*u) == units)
            .map(|(_, u)| *u)
    });
    (name, unit)
}

pub(super) fn analog(d: &Inputs, eps: &[&Endpoint], side: Side) -> String {
    let cluster = side.analog_cluster();
    let prefix = match side {
        Side::Input => "in",
        Side::Output => "out",
    };
    let mut lists: [Vec<Json>; 9] = Default::default();
    for ep in eps {
        let (label, homeassistant) = label(ep, cluster);
        let (name, unit) = name_and_unit(ep, cluster, prefix);
        let description = format!(
            "Analog {} {} on endpoint {}",
            side.title(),
            label_or(label.as_ref(), &name),
            ep.ep_id
        );
        let value = |attribute| ep.attribute(cluster, attribute).cloned();
        // a resolution gives the step and the precision
        let resolution = value("resolution")
            .and_then(|r| r.as_f64())
            .filter(|r| r.is_finite() && *r > 0.0);
        let entries = [
            json!(name),
            label.unwrap_or(Json::Null),
            value("minPresentValue").unwrap_or(Json::Null),
            value("maxPresentValue").unwrap_or(Json::Null),
            resolution.map_or(Json::Null, crate::number_json),
            json!(description),
            json!(unit),
            homeassistant,
            json!(resolution.map(resolution_to_decimal_precision)),
        ];
        for (list, entry) in lists.iter_mut().zip(entries) {
            list.push(entry);
        }
    }
    let [
        names_,
        labels,
        mins,
        maxs,
        steps,
        descriptions,
        units,
        homeassistants,
        precisions,
    ] = lists;
    let mut args = json!({
        "name": names_,
        "label": labels,
        "value_min": mins,
        "value_max": maxs,
        "value_step": steps,
        "cluster": cluster,
        "attribute": "presentValue",
        "reporting": {"min": "MIN", "max": "MAX", "change": 1},
        "description": descriptions,
        "access": side.access(),
    });
    if !d.only_first(eps) {
        args["endpoint_names"] = json!(names(eps));
    }
    args["unit"] = json!(units);
    args["homeassistant"] = json!(homeassistants);
    args["precision"] = json!(precisions);
    call("numeric", &args)
}

/// herdsman's `resolutionToDecimalPrecision`: the decimals of a resolution that was a decimal
/// fraction before its float32 conversion.
fn resolution_to_decimal_precision(resolution: f64) -> u32 {
    const EPSILON: f64 = 1.0 / 8_388_608.0; // 2 ** -23
    let threshold = EPSILON * resolution.abs().max(1.0);
    for d in 0..16 {
        let k = 10f64.powi(d);
        let n = js::math_round(resolution * k);
        if n == 0.0 {
            continue;
        }
        if (resolution * k - n).abs() <= threshold * k {
            return d.unsigned_abs();
        }
    }
    // the decimals of epsilon
    7
}

#[cfg(test)]
mod tests {
    use super::resolution_to_decimal_precision;

    #[test]
    fn resolutions_give_herdsmans_precision() {
        // herdsman-converters' `resolutionToDecimalPrecision` of the same values (float32
        // resolutions as a device reports them)
        for (resolution, precision) in [
            (f64::from(0.1f32), 1),
            (f64::from(0.01f32), 2),
            (0.5, 1),
            (1.0, 0),
            (25.0, 0),
            (f64::from(0.001f32), 3),
            (0.25, 2),
            (1e-9, 9),
        ] {
            assert_eq!(resolution_to_decimal_precision(resolution), precision);
        }
    }
}
