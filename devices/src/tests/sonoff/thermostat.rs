//! TRV-ZBT and TP-WGZBA: the shared schedule, temporary mode and history code, the TRV linkage
//! and the panel settings. Expected writes, commands and states come from herdsman's converters
//! run in node against a mock endpoint.

use serde_json::{Value as Json, json};

use super::*;

struct Device {
    reg: Registry,
    def: rhai::Shared<Definition>,
    dev: DeviceRecord,
}

impl Device {
    fn new(model: &str, ieee: &str) -> Self {
        let reg = registry();
        let dev = sonoff_device(model, ieee);
        let def = reg.find_device(&dev).expect(model);
        Self { reg, def, dev }
    }

    /// `/set` of `message` through the converter of `key`: the logged actions and the state.
    fn set(&self, state: Json, message: Json, key: &str) -> Result<(Vec<Json>, Json), String> {
        set_with(&self.reg, &self.def, &self.dev, state, message, key)
            .map(|r| {
                (
                    r.actions.iter().map(logged).collect(),
                    Json::Object(r.state),
                )
            })
            .map_err(|e| e.to_string())
    }

    fn convert(&self, state: Json, m: ZclMessage) -> Json {
        convert_in(&self.reg, &self.def, &self.dev, state, m)
    }
}

#[test]
fn temporary_mode_like_herdsman() {
    let trv = Device::new("TRV-ZBT", "0x00124b00000003a1");
    let tp = Device::new("TP-WGZBA", "0x00124b00000003a2");
    let timer = json!({"temporary_mode_mode": "timer", "temporary_mode_duration": 90,
                       "temporary_mode_target_temperature": 21.5});
    let (log, state) = trv
        .set(json!({}), timer.clone(), "temporary_mode_mode")
        .unwrap();
    assert_eq!(
        log,
        [
            json!(["write", "customSonoffTrvzbt", {"temporaryModeTime": 5400}]),
            json!(["write", "customSonoffTrvzbt", {"temporaryModeTemp": 2150}]),
            json!(["write", "customSonoffTrvzbt", {"temporaryMode": 1}]),
        ]
    );
    assert_eq!(state, timer);
    let (log, state) = tp
        .set(json!({}), timer.clone(), "temporary_mode_mode")
        .unwrap();
    assert_eq!(
        log,
        [json!([
            "command",
            "customSonoffTpWgzba",
            0x11,
            [2, 24, 21, 0, 0, 102, 8]
        ])]
    );
    assert_eq!(state, timer);

    // boost caps the duration from the state at 180 minutes and heats at 30 °C
    let boost = json!({"temporary_mode_mode": "boost"});
    let (log, state) = trv
        .set(
            json!({"temporary_mode_duration": 300}),
            boost.clone(),
            "temporary_mode_mode",
        )
        .unwrap();
    assert_eq!(
        log[0],
        json!(["write", "customSonoffTrvzbt", {"temporaryModeTime": 10800}])
    );
    assert_eq!(
        log[2],
        json!(["write", "customSonoffTrvzbt", {"temporaryMode": 0}])
    );
    assert_eq!(
        state,
        json!({"temporary_mode_mode": "boost", "temporary_mode_duration": 180,
                             "temporary_mode_target_temperature": 30})
    );
    let (log, _) = tp
        .set(
            json!({"temporary_mode_duration": 300}),
            boost,
            "temporary_mode_mode",
        )
        .unwrap();
    assert_eq!(
        log,
        [json!([
            "command",
            "customSonoffTpWgzba",
            0x11,
            [1, 48, 42, 0, 0, 184, 11]
        ])]
    );

    let disabled = json!({"temporary_mode_mode": "disabled"});
    let (log, state) = trv
        .set(json!({}), disabled.clone(), "temporary_mode_mode")
        .unwrap();
    assert_eq!(
        log,
        [json!(["write", "customSonoffTrvzbt", {"temporaryMode": 255}])]
    );
    assert_eq!(
        state,
        json!({"temporary_mode_mode": "disabled", "temporary_mode_duration": 5,
                             "temporary_mode_target_temperature": 30})
    );
    let (log, _) = tp.set(json!({}), disabled, "temporary_mode_mode").unwrap();
    assert_eq!(
        log,
        [json!([
            "command",
            "customSonoffTpWgzba",
            0x11,
            [0, 0, 0, 0, 0]
        ])]
    );

    assert_eq!(
        trv.set(
            json!({}),
            json!({"temporary_mode_duration": 2000}),
            "temporary_mode_duration"
        ),
        Err(
            "Invalid temporary_mode_duration: expected value between 1-1440 (inclusive), got 2000"
                .into()
        )
    );

    let report = json!({"temporaryMode": 1, "temporaryModeTime": 5400, "temporaryModeTemp": 2150});
    assert_eq!(
        trv.convert(
            json!({}),
            msg("customSonoffTrvzbt", "attributeReport", report)
        ),
        timer
    );
    // TP-WGZBA confirms `setTemporaryMode` with `[status, mode, ..]`; the target stays cached
    let response = frame(
        "customSonoffTpWgzba",
        &[0x19, 0x05, 0x11, 0, 2, 0, 0, 0, 0, 0],
    );
    assert_eq!(
        tp.convert(json!({"temporary_mode_duration": 90}), response),
        json!({"temporary_mode_mode": "timer", "temporary_mode_duration": 90,
               "temporary_mode_target_temperature": 30})
    );
}

#[test]
fn weekly_schedule_groups_like_herdsman() {
    for (model, cluster) in [
        ("TRV-ZBT", "customSonoffTrvzbt"),
        ("TP-WGZBA", "customSonoffTpWgzba"),
    ] {
        let d = Device::new(model, "0x00124b00000003a3");
        let message = json!({
            "schedule_group_to_edit": "2",
            "weekly_schedule_monday": "00:00/18 06:30/21.5 22:00/17",
            "weekly_schedule_tuesday": "00:00/18 06:30/21.5 22:00/17",
            "weekly_schedule_sunday": "00:00/20",
        });
        let (log, state) = d
            .set(json!({}), message.clone(), "weekly_schedule_monday")
            .unwrap();
        assert_eq!(
            log,
            [
                json!([
                    "command",
                    cluster,
                    0x13,
                    [1, 1, 1, 3, 6, 1, 0, 0, 8, 7, 134, 1, 102, 8, 40, 5, 164, 6]
                ]),
                json!(["command", cluster, 0x13, [1, 1, 1, 1, 1, 1, 0, 0, 208, 7]]),
            ],
            "{model}"
        );
        assert_eq!(state, message);
        let friday = |v: &str| {
            d.set(
                json!({}),
                json!({"weekly_schedule_friday": v}),
                "weekly_schedule_friday",
            )
        };
        assert_eq!(
            friday("06:00/20"),
            Err("Invalid schedule for friday: the first transition of each day should start at 00:00".into())
        );
        assert_eq!(
            friday("00:00/31"),
            Err("Invalid schedule for friday: temperature value must be between 5-30 (inclusive), found: 31".into())
        );
        let (log, _) = d
            .set(
                json!({}),
                json!({"schedule_active_group": "3"}),
                "schedule_active_group",
            )
            .unwrap();
        assert_eq!(
            log,
            [json!(["write", cluster, {"weeklyScheduleActiveNum": 2}])]
        );
        let (log, _) = d
            .set(
                json!({}),
                json!({"schedule_group_to_edit": "3"}),
                "schedule_group_to_edit",
            )
            .unwrap();
        assert_eq!(log, [json!(["command", cluster, 0x13, [1, 0, 2]])]);

        let report = msg(
            cluster,
            "attributeReport",
            json!({"weeklyScheduleActiveNum": 2}),
        );
        assert_eq!(
            d.convert(json!({}), report),
            json!({"schedule_active_group": "3"})
        );
        // the transitions of the edited group are mirrored into the day texts
        let response = [
            0x19, 0x07, 0x13, 1, 0, 2, 2, 0x06, 1, 0, 0, 0x08, 0x07, 0x86, 0x01, 0x66, 0x08,
        ];
        assert_eq!(
            d.convert(json!({}), frame(cluster, &response)),
            json!({"schedule_group_to_edit": "3", "weekly_schedule_monday": "00:00/18 06:30/21.5",
                   "weekly_schedule_tuesday": "00:00/18 06:30/21.5"})
        );
    }
}

#[test]
fn trv_zbt_linkage_like_herdsman() {
    let d = Device::new("TRV-ZBT", "0x00124b00000003a4");
    let array = |e: &[u8]| {
        json!(["write", "customSonoffTrvzbt",
               {"24606": {"value": {"elementType": 32, "elements": e}, "type": 72}}])
    };
    let (log, state) = d
        .set(
            json!({"remote_setpoint_temperature": 21.5}),
            json!({"remote_temperature_linkage": "OFF"}),
            "remote_temperature_linkage",
        )
        .unwrap();
    assert_eq!(log, [array(&[1, 1, 0, 2, 3, 0, 102, 8])]);
    assert_eq!(state, json!({"remote_temperature_linkage": "OFF"}));
    let (log, _) = d
        .set(
            json!({"remote_temperature_linkage": "ON"}),
            json!({"remote_setpoint_temperature": 22.5}),
            "remote_setpoint_temperature",
        )
        .unwrap();
    assert_eq!(log, [array(&[1, 1, 0, 2, 3, 1, 202, 8])]);
    assert_eq!(
        d.set(json!({}), json!({"remote_setpoint_temperature": 31}), "remote_setpoint_temperature"),
        Err("Invalid remote_setpoint_temperature: expected number between 5-30 °C (inclusive), got 31".into())
    );
    let report = json!({"remoteAttributeLinkage": [1, 1, 0, 2, 3, 1, 0x34, 0x08]});
    assert_eq!(
        d.convert(
            json!({}),
            msg("customSonoffTrvzbt", "attributeReport", report)
        ),
        json!({"remote_temperature_linkage": "ON", "remote_setpoint_temperature": 21})
    );
}

#[test]
fn tp_wgzba_settings_like_herdsman() {
    let d = Device::new("TP-WGZBA", "0x00124b00000003a5");
    const C: &str = "customSonoffTpWgzba";
    let array = |e: &[u8]| json!(["write", C, {"24606": {"value": {"elementType": 32, "elements": e}, "type": 72}}]);
    let set = |state: Json, key: &str, value: Json| d.set(state, json!({ key: value }), key);

    let (log, _) = set(json!({}), "external_temperature_input", json!(21.5)).unwrap();
    assert_eq!(log, [array(&[1, 1, 0, 1, 3, 1, 102, 8])]);
    let (log, _) = set(
        json!({"external_temperature_input": 21.5}),
        "temperature_sensor_select",
        json!("local_temperature"),
    )
    .unwrap();
    assert_eq!(log, [array(&[1, 1, 0, 1, 3, 0, 102, 8])]);
    assert_eq!(
        set(json!({}), "temperature_sensor_select", json!("remote_temperature")),
        Err("Invalid temperature_sensor_select: external_temperature_input must be set before a non-local temperature_sensor_select".into())
    );

    let (log, state) = set(
        json!({"hysteresis_high": 1.4}),
        "hysteresis_low",
        json!(-0.6),
    )
    .unwrap();
    assert_eq!(
        log,
        [
            json!(["write", C, {"temperatureControlThreshold": [{"elmType": 41, "elmVal": -60}, {"elmType": 41, "elmVal": 140}]}])
        ]
    );
    assert_eq!(
        state,
        json!({"hysteresis_low": -0.6, "hysteresis_high": 1.4})
    );
    let (log, _) = set(json!({}), "night_mode_period", json!("22:30-06:00")).unwrap();
    assert_eq!(
        log,
        [
            json!(["write", C, {"screenNightModePeriod": [{"elmType": 33, "elmVal": 1350}, {"elmType": 33, "elmVal": 360}]}])
        ]
    );
    assert_eq!(
        set(json!({}), "night_mode_period", json!("22:30")),
        Err("Invalid night_mode_period: expected HH:mm-HH:mm".into())
    );
    let (log, _) = set(
        json!({"boiler_dry_contact_output": "normally_closed_nc"}),
        "hydronic_underfloor_heating_relay_output",
        json!("normally_closed_nc"),
    )
    .unwrap();
    assert_eq!(log, [json!(["write", C, {"relayOutputType": 3}])]);
    let (log, _) = set(json!({}), "factory_reset", json!("reset")).unwrap();
    assert_eq!(log, [json!(["command", "genBasic", 0, []])]);

    let report = |data: Json| d.convert(json!({}), msg(C, "attributeReport", data));
    assert_eq!(
        report(
            json!({"temperatureControlThreshold": [{"elmType": 41, "elmVal": -60}, {"elmType": 41, "elmVal": 140}]})
        ),
        json!({"hysteresis_low": -0.6, "hysteresis_high": 1.4})
    );
    assert_eq!(
        report(
            json!({"screenNightModePeriod": [{"elmType": 33, "elmVal": 1350}, {"elmType": 33, "elmVal": 360}]})
        ),
        json!({"night_mode_period": "22:30-06:00"})
    );
    assert_eq!(
        report(json!({"relayOutputType": 2, "currentNtcTemperature": 2150})),
        json!({"hydronic_underfloor_heating_relay_output": "normally_open_no",
               "boiler_dry_contact_output": "normally_closed_nc", "ntc_temperature": "21.50 °C"})
    );
    assert_eq!(
        report(json!({"remoteAttributeLinkage": [1, 1, 0, 1, 3, 3, 0x66, 0x08]})),
        json!({"temperature_sensor_select": "remote_temperature", "external_temperature_input": 21.5})
    );
}

#[test]
fn temperature_control_history_request() {
    let d = Device::new("TRV-ZBT", "0x00124b00000003a6");
    let value = json!({"type": "day", "time_range": {"start": "2026-05-20T00:00:00+02:00",
                                                      "end": "2026-05-20T03:00:00+02:00"}});
    let key = "read_temperature_control_history";
    let (log, state) = d
        .set(json!({}), json!({ key: value.clone() }), key)
        .unwrap();
    // device seconds are local time since 2000: only their difference is independent of the zone
    let Json::Array(payload) = &log[0][3] else {
        panic!("{log:?}")
    };
    let bytes: Vec<u8> = payload
        .iter()
        .map(|b| u8::try_from(b.as_u64().unwrap()).unwrap())
        .collect();
    let le32 = |i: usize| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
    assert_eq!(
        (bytes[0], le32(5) - le32(1), &bytes[9..]),
        (0, 3 * 3600, &[0xff, 0xff][..])
    );
    assert_eq!(log[0][2], json!(0x0e));
    assert_eq!(state, json!({ key: value }));
    // the answer fills in the request's intervals
    let response = [
        0x19, 0x09, 0x0e, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0xc2, 0, 0xff, 0xff, 0xc8, 0,
    ];
    let out = d.convert(json!({}), frame("customSonoffTrvzbt", &response));
    assert_eq!(
        out["temperature_control_history"]["temperature_data"],
        json!([
            {"value": 19.4, "start_time": "2026-05-20T00:00:00+02:00", "end_time": "2026-05-20T01:00:00+02:00"},
            {"value": 20, "start_time": "2026-05-20T02:00:00+02:00", "end_time": "2026-05-20T03:00:00+02:00"},
        ])
    );
    assert_eq!(
        d.set(json!({}), json!({ key: {"type": "week"} }), key),
        Err(
            "Invalid read_temperature_control_history.type: expected day, month or half_year"
                .into()
        )
    );
}

/// `m.thermostat` of TRV-ZBL configures like herdsman's run against a mock endpoint.
#[test]
fn trv_zbl_thermostat_configure_like_herdsman() {
    let d = Device::new("TRV-ZBL", "0x00124b00000003a7");
    let steps: Vec<Json> = flat_configure(&d.def)
        .iter()
        .filter_map(|a| match a {
            Action::Optional(a) => Some(logged(a)),
            Action::Zcl(ZclAction::Bind { cluster, .. }) => Some(json!(["bind", cluster])),
            Action::Zcl(ZclAction::ConfigureReporting {
                cluster,
                attribute,
                min,
                max,
                change,
                ..
            }) => Some(json!(["report", cluster, attribute, min, max, change])),
            Action::ReadInBatches { attributes, .. } => Some(json!(["batches", attributes.len()])),
            _ => None,
        })
        .take(11)
        .collect();
    let t = "hvacThermostat";
    assert_eq!(
        steps,
        [
            json!(["batches", 21]),
            json!(["bind", t]),
            json!(["bind", t]),
            json!(["report", t, "localTemp", 0, 3600, 50]),
            json!(["read", t, ["localTemp"]]),
            json!(["read", t, ["localTemperatureCalibration"]]),
            json!(["bind", t]),
            json!(["report", t, "occupiedHeatingSetpoint", 0, 3600, 10]),
            json!(["read", t, ["occupiedHeatingSetpoint"]]),
            json!(["bind", t]),
            json!(["report", t, "systemMode", 10, 3600, 0]),
        ]
    );
}
