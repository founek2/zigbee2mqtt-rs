//! WS90 weather station; the expected payloads are herdsman's WS90 `fromZigbee` converters run
//! in node on the same reports, each payload merged into the state as zigbee2mqtt does.

use serde_json::{Value as Json, json};

use super::*;

/// Runs `reports` in order, merging each payload into the state; returns the payloads and the
/// actions of the responders.
fn run(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    reports: &[(&str, Json)],
) -> (Vec<Json>, Vec<Action>) {
    let (mut state, mut payloads, mut actions) = (Payload::new(), vec![], vec![]);
    for (cluster, data) in reports {
        let m = msg(cluster, "attributeReport", data.clone());
        let options = Payload::new();
        let dev = &Arc::new(dev.test_copy());
        let meta = Meta {
            state: &state,
            options: &options,
            ..plain_meta(reg, def, dev)
        };
        let payload = reg.convert_from_zigbee(def, &m, &meta);
        actions.extend(reg.respond(def, &m, &meta));
        state.extend(payload.clone());
        payloads.push(Json::Object(payload));
    }
    (payloads, actions)
}

#[test]
fn ws90_readings_calculations_and_zero_frames() {
    let reg = registry();
    let dev = shelly_device("Ecowitt WS90", "0x8c65a3fffe000301");
    let def = reg.find_device(&dev).expect("WS90");
    let (payloads, actions) = run(
        &reg,
        &def,
        &dev,
        &[
            ("msTemperatureMeasurement", json!({"measuredValue": 2150})),
            ("msRelativeHumidity", json!({"measuredValue": 6500})),
            ("msPressureMeasurement", json!({"measuredValue": 10132})),
            ("msIlluminanceMeasurement", json!({"measuredValue": 40001})),
            (
                "shellyWS90Wind",
                json!({"windSpeed": 35, "windDirection": 2700, "gustSpeed": 65535}),
            ),
            (
                "shellyWS90Rain",
                json!({"rainStatus": 1, "precipitation": 125}),
            ),
            // the UV "no value" marker
            ("shellyWS90UV", json!({"uvIndex": 255})),
            // zero frames
            ("msTemperatureMeasurement", json!({"measuredValue": 0})),
            (
                "shellyWS90Rain",
                json!({"rainStatus": 0, "precipitation": 0}),
            ),
        ],
    );
    let calc = json!({"dew_point": 14.6, "humidex": 25.2, "apparent_temperature": 25.2});
    let with = |base: Json, extra: Json| {
        let mut m = base.as_object().cloned().unwrap();
        m.extend(extra.as_object().cloned().unwrap());
        Json::Object(m)
    };
    assert_eq!(
        payloads,
        [
            json!({"temperature": 21.5, "apparent_temperature": 21.5}),
            with(calc.clone(), json!({"humidity": 65, "heat_stress": 42})),
            with(
                calc.clone(),
                json!({"pressure": 10132, "heat_stress": 42, "pressure_trend": 0})
            ),
            with(
                calc.clone(),
                json!({"illuminance": 10000, "heat_stress": 46, "pressure_trend": 0,
                       "weather_condition": "cloudy"})
            ),
            with(
                calc.clone(),
                json!({"wind_speed": 3.5, "wind_direction": 270, "heat_stress": 39,
                       "wind_chill": 21.5, "pressure_trend": 0, "weather_condition": "cloudy"})
            ),
            with(
                calc,
                json!({"rain_status": true, "precipitation": 12.5, "heat_stress": 28,
                       "wind_chill": 21.5, "pressure_trend": 0, "weather_condition": "cloudy",
                       "rain_rate": 0})
            ),
            json!({}),
            json!({}),
            json!({}),
        ]
    );
    // `meta.ws90` is saved with the first reading, then at most once a minute
    let saves: Vec<&Json> = actions
        .iter()
        .filter_map(|a| match a {
            Action::SetDeviceField {
                field: DeviceField::Meta(key),
                value,
                ..
            } if key == "ws90" => Some(value),
            _ => None,
        })
        .collect();
    assert_eq!(saves.len(), 1, "{actions:?}");
    assert_eq!(saves[0]["state"], json!({"temperature": 21.5}));
}

/// The readings and histories kept in `meta.ws90` survive a restart.
#[test]
fn ws90_meta_is_loaded_from_the_device_record() {
    let reg = registry();
    let mut dev = shelly_device("Ecowitt WS90", "0x8c65a3fffe000302");
    dev.meta.insert(
        "ws90".into(),
        json!({"state": {"temperature": 21.5, "humidity": 65}, "lastSave": 0}),
    );
    let def = reg.find_device(&dev).unwrap();
    let (payloads, _) = run(
        &reg,
        &def,
        &dev,
        &[("msIlluminanceMeasurement", json!({"measuredValue": 40001}))],
    );
    assert_eq!(payloads[0]["dew_point"], json!(14.6));
    assert_eq!(payloads[0]["weather_condition"], "cloudy");
}
