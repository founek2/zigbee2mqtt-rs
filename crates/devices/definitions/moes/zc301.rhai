// Moes ZC301 — Zigbee curtain motor
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZC301").

device(#{
    fingerprint: [
        #{ model_id: "TS030F", manufacturer_name: "_TZ3210_hs01bacp" },
    ],
    model: "ZC301",
    vendor: "Moes",
    description: "Zigbee curtain motor",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::battery(),
        e::enum_("calibration", access::SET, ["enter_mode", "up_start", "save_limit", "down_start"]).with_description("Enter mode (F002=0) and wait for automatic movement to stop; start up (1), STOP to save, start down (2), STOP to save. The motor reports completion (3).").with_category("config"),
        e::binary("calibration_completed", access::STATE, true, false).with_description("Whether the device has reported calibration completion since the last calibration action"),
        e::enum_("work_state", access::STATE, ["standby", "opening", "closing"]).with_category("diagnostic"),
        e::numeric("time_total", access::STATE).with_label("Total travel time").with_unit("s").with_description("Total travel time reported by the device after calibration").with_value_min(0).with_value_max(120),
        e::enum_("charge_state", access::STATE, ["uncharged", "charging", "charged"]).with_category("diagnostic"),
        e::binary("curtain_close_direction", access::STATE_SET, "DOWN", "UP").with_category("config"),
        e::binary("charge_led_switch", access::STATE_SET, "ON", "OFF").with_category("config"),
    ],

    from_zigbee: [
        #{ cluster: "closuresWindowCovering", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| calibration_status(msg.data.tuyaMotorReversal) },
    ],
    to_zigbee: [
        // position and state come back from the device
        #{ key: ["position"], options: [e::invert_cover(), e::cover_position_tilt_disable_report()],
           convert_set: |key, value, meta| tz::cover_position_tilt().convert_set(key, value, meta).actions },
        #{ key: ["state"], convert_set: |key, value, meta| {
            if type_of(value) != "string" { throw "Invalid cover state"; }
            if value.to_upper() != "STOP" { return tz::cover_state().convert_set(key, value, meta).actions; }
            if meta.is_group { throw "ZC301 STOP does not support groups"; }
            #{ actions: [stop()], state: #{ state: "STOP" } }
        } },
        #{ key: ["calibration"], convert_set: |key, value, meta| {
            if meta.is_group { throw "ZC301 calibration does not support groups"; }
            if value == "save_limit" { return [stop()]; }
            let action = switch value { "enter_mode" => 0, "up_start" => 1, "down_start" => 2 };
            if action == () { throw `Invalid ZC301 calibration action: ${js_string(value)}`; }
            #{ actions: [zcl::write("closuresWindowCovering", [["tuyaMotorReversal", action]])], state: #{ calibration_completed: false } }
        } },
        #{ key: ["curtain_close_direction", "charge_led_switch"], convert_set: |key, value, meta| {
            if meta.is_group { throw "ZC301 configuration does not support groups"; }
            let setting = if key == "curtain_close_direction" { #{ dp: 107, on: "DOWN", off: "UP" } } else { #{ dp: 155, on: "ON", off: "OFF" } };
            if value != setting.on && value != setting.off { throw `Invalid ${key}`; }
            // nextZc301Seq: one counter for all devices, in the high byte of the sequence number
            let count = store_get("zc301", "tsn", 0) % 255 + 1;
            store_put("zc301", "tsn", count);
            [tuya::send_dp(setting.dp, tuya::DP_BOOL, value == setting.on, #{ send_command: "sendData", seq: count * 256 })]
        } },
    ],

    extend: [
        custom_cluster("closuresWindowCovering", 258, #{ "tuyaMovingState": #{ id: 61440, type: 48, write: true, max: 255 }, "tuyaCalibration": #{ id: 61441, type: 48, write: true, max: 255 }, "tuyaMotorReversal": #{ id: 61442, type: 48, write: true, max: 255 }, "moesCalibrationTime": #{ id: 61443, type: 33, write: true, max: 65535 }, "tuyaSwitchType": #{ id: 32768, type: 48, write: true, max: 255 } }),
        without_to_zigbee(tuya::datapoints([
            [3, (), #{ from: |v, meta| {
                let raw = js_number(v);
                if raw.is_nan() || raw < 0 || raw > 100 { return #{}; }
                #{ position: if js_truthy(meta.options.invert_cover) { raw } else { 100 - raw } }
            } }],
            [5, (), #{ from: |v, meta| calibration_status(v) }],
            [7, (), #{ from: |v, meta| switch v {
                0 => #{ work_state: "standby", state: "STOP" },
                1 => #{ work_state: "opening", state: "OPEN" },
                2 => #{ work_state: "closing", state: "CLOSE" },
                _ => #{},
            } }],
            [10, "time_total", #{ from: |v, meta| js_number(to_fixed(js_number(v) * 0.001, 3)) }],
            [13, "battery", "raw"],
            [101, "charge_state", #{ lookup: #{ "uncharged": tuya::enum_(0), "charging": tuya::enum_(1), "charged": tuya::enum_(2) } }],
            [107, "curtain_close_direction", #{ lookup: #{ "UP": false, "DOWN": true } }],
            [155, "charge_led_switch", "onOff"],
        ])),
    ],

    configure: [
        tuya::configure_magic_packet(),
    ],
});

fn stop() {
    zcl::command("closuresWindowCovering", "stop", #{}, #{ disable_response: true, disable_default_response: false })
}

fn calibration_status(v) {
    if !is_integer(v) || v < 0 || v > 3 { return (); }
    #{ calibration_completed: v == 3 }
}
