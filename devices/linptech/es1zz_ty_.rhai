// Linptech ES1ZZ(TY) — mmWave Presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/linptech.ts, "ES1ZZ(TY)").

device(#{
    fingerprint: [
        #{ model_id: "TS0225", manufacturer_name: "_TZ3218_awarhusb" },
        #{ model_id: "TS0225", manufacturer_name: "_TZ3218_t9ynfz4x" },
        #{ model_id: "TS0225", manufacturer_name: "_TZ3218_ewrxirng" },
    ],
    model: "ES1ZZ(TY)",
    vendor: "Linptech",
    description: "mmWave Presence sensor",
    white_label: [
        #{ vendor: "Momax", model: "SL12S", description: "mmWave Presence sensor", fingerprint: [#{ manufacturer_name: "_TZ3218_ewrxirng" }] },
    ],

    exposes: [
        e::occupancy().with_description("Presence state"),
        e::illuminance(),
        e::numeric("target_distance", access::STATE).with_unit("cm").with_description("Distance to target"),
        e::numeric("motion_detection_distance", access::STATE_SET).with_unit("cm").with_description("Motion detection distance").with_value_min(0).with_value_max(600).with_value_step(75),
        e::numeric("presence_keep_time", access::STATE).with_unit("min").with_description("Presence keep time"),
        e::numeric("motion_detection_sensitivity", access::STATE_SET).with_description("Motion detection sensitivity").with_value_min(0).with_value_max(5).with_value_step(1),
        e::numeric("static_detection_sensitivity", access::STATE_SET).with_description("Static detection sensitivity").with_value_min(0).with_value_max(5).with_value_step(1),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Time after which the device will check again for presence").with_value_min(0).with_value_max(10000).with_value_step(1),
        e::binary("led_indicator", access::STATE_SET, true, false).with_description("LED Presence Indicator"),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), #{ cluster: "manuSpecificTuya2", types: ["attributeReport"], convert: |msg, meta| { let r = #{}; for f in [["57354", "target_distance"], ["57355", "motion_detection_distance"], ["57348", "motion_detection_sensitivity"], ["57349", "static_detection_sensitivity"], ["57345", "presence_keep_time"]] { if msg.data[f[0]] != () { r[f[1]] = msg.data[f[0]]; } } if msg.data["57353"] != () { r.led_indicator = msg.data["57353"] == 1; } r } }, #{ cluster: "msIlluminanceMeasurement", types: ["raw"], convert: |msg, meta| { let b = msg.data.raw; let v = b.byte(7) * 256 + b.byte(6); #{ illuminance: if v == 0 { 0 } else { math_round(10.0 ** ((v - 1) / 10000.0)) } } } }],
    to_zigbee: [#{ key: ["motion_detection_distance", "motion_detection_sensitivity", "static_detection_sensitivity", "led_indicator"], convert_set: |key, value, meta| { if key != "led_indicator" { assert_number(value, key); } #{ actions: [switch key { "motion_detection_distance" => zcl::write("manuSpecificTuya2", 57355, "uint16", value), "motion_detection_sensitivity" => zcl::write("manuSpecificTuya2", 57348, "uint8", value), "static_detection_sensitivity" => zcl::write("manuSpecificTuya2", 57349, "uint8", value), _ => zcl::write("manuSpecificTuya2", 57353, "bool", if js_truthy(value) { 1 } else { 0 }) }] } } }],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [101, "fading_time", "raw"],
        ]),
    ],
});
