// Nous H1Z — Thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition "SEA801-Zigbee/SEA802-Zigbee" (Saswell,
// src/devices/saswell.ts) with its legacy Saswell converters; H1Z is its white label identified
// by the manufacturer name. Like herdsman's, the converters handle the first datapoint of a
// message and publish no state for /set. The legacy weekly schedule converters
// (`tuya_thermostat_weekly_schedule*`, no expose) are not ported.

// JavaScript `Math.round`
fn js_round(x) {
    (x.to_float() + 0.5).floor().to_int()
}

// legacy.fz.saswell_thermostat
fn saswell_from_zigbee(msg) {
    let dpv = msg.data.dpValues[0];
    let value = tuya::dp_value(dpv);
    let on_off = |v| if v { "ON" } else { "OFF" };
    switch dpv.dp {
        3 => #{ heating: on_off.call(value), running_state: if value { "heat" } else { "idle" } },
        8 => #{ window_detection: on_off.call(value) },
        10 => #{ frost_detection: on_off.call(value) },
        27 => #{ local_temperature_calibration: if value > 6 { 4294967295 - value } else { value } },
        40 => #{ child_lock: if value { "LOCK" } else { "UNLOCK" } },
        101 => #{ system_mode: if value { "heat" } else { "off" } },
        102 => #{ local_temperature: precision_round(value / 10.0, 1) },
        103 => #{ current_heating_setpoint: precision_round(value / 10.0, 1) },
        105 => #{ battery_low: value != 0 && value != false },
        106 => if value { #{ away_mode: "ON", preset_mode: "away" } } else { #{ away_mode: "OFF", preset_mode: "none" } },
        // constants.thermostatScheduleMode
        107 => switch value { 0 => #{ schedule_mode: "heat" }, 1 => #{ schedule_mode: "cool" }, _ => () },
        108 => if value { #{ system_mode: "auto" } } else { () },
        130 => #{ anti_scaling: on_off.call(value) },
        _ => (),
    }
}

// legacy.tz.saswell_thermostat_*
fn saswell_to_zigbee(key, value) {
    switch key {
        "current_heating_setpoint" => #{ actions: [tuya::send_dp(103, tuya::DP_VALUE, js_round(value * 10))] },
        // older Saswell TRVs need the delay to work reliably
        "system_mode" => #{ actions: [
            tuya::send_dp(101, tuya::DP_BOOL, value != "off"),
            zcl::wait(3000),
            tuya::send_dp(108, tuya::DP_BOOL, value == "auto"),
        ] },
        "away_mode" => #{ actions: [tuya::send_dp(106, tuya::DP_BOOL, value == "ON")] },
        "child_lock" => #{ actions: [tuya::send_dp(40, tuya::DP_BOOL, value == "LOCK")] },
        "window_detection" => #{ actions: [tuya::send_dp(8, tuya::DP_BOOL, value == "ON")] },
        "frost_detection" => #{ actions: [tuya::send_dp(10, tuya::DP_BOOL, value == "ON")] },
        "anti_scaling" => #{ actions: [tuya::send_dp(130, tuya::DP_BOOL, value == "ON")] },
        "local_temperature_calibration" => {
            let v = if value < 0 { 4294967295 + value + 1 } else { value };
            #{ actions: [tuya::send_dp(27, tuya::DP_VALUE, v)] }
        }
    }
}

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_3yp57tby" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_3ymoslep" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_3ymoslep" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_3ymoslep" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_3ymoslep" },
    ],
    model: "H1Z",
    vendor: "Nous",
    description: "Thermostatic radiator valve",

    exposes: [
        e::battery_low(),
        e::binary("anti_scaling", access::STATE_SET, "ON", "OFF").with_description("Enables/disables bi-weekly anti-scaling feature"),
        e::window_detection(),
        e::child_lock(),
        e::away_mode(),
        e::binary("heating", access::STATE, "ON", "OFF").with_description("Device valve is open or closed (heating or not)"),
        e::climate()
            .with_setpoint("current_heating_setpoint", 5, 30, 0.5, access::STATE_SET)
            .with_local_temperature(access::STATE)
            .with_system_mode(["off", "heat", "auto"], access::STATE_SET)
            .with_running_state(["idle", "heat"], access::STATE)
            // range -6..6, step 1: https://github.com/Koenkk/zigbee2mqtt/issues/11777
            .with_local_temperature_calibration(-6, 6, 1, access::STATE_SET),
    ],
    from_zigbee: [#{
        cluster: "manuSpecificTuya",
        types: ["commandDataResponse", "commandDataReport"],
        convert: |msg, meta| saswell_from_zigbee(msg),
    }],
    to_zigbee: [#{
        key: [
            "current_heating_setpoint", "system_mode", "away_mode", "child_lock", "window_detection",
            "frost_detection", "local_temperature_calibration", "anti_scaling",
        ],
        convert_set: |key, value, meta| saswell_to_zigbee(key, value),
    }],

    extend: [tuya::base(#{ bind_basic_on_configure: true, time_start: "1970" })],
});
