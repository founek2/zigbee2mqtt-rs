// Tuya ZG-205Z — 5.8 GHz human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZG-205Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_dapwryy7" },
    ],
    model: "ZG-205Z",
    vendor: "Tuya",
    description: "5.8 GHz human presence sensor",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::enum_("presence_state", access::STATE, ["none", "presence", "peaceful", "small_movement", "large_movement"]).with_description("The presence state"),
        e::numeric("target_distance", access::STATE).with_unit("m").with_description("Target distance").with_value_min(0).with_value_max(10).with_value_step(0.01),
        e::illuminance(),
        e::binary("indicator", access::STATE_SET, "ON", "OFF").with_description("LED Indicator"),
        e::numeric("none_delay_time", access::STATE_SET).with_unit("Sec").with_description("Hold delay time").with_value_min(0).with_value_max(28800).with_value_step(1),
        e::numeric("move_detection_max", access::STATE_SET).with_unit("m").with_description("Move detection max distance").with_value_min(0).with_value_max(10).with_value_step(0.01),
        e::numeric("move_detection_min", access::STATE_SET).with_unit("m").with_description("Move detection min distance").with_value_min(0).with_value_max(10).with_value_step(0.01),
        e::numeric("small_move_detection_max", access::STATE_SET).with_unit("m").with_description("Small move detection max distance").with_value_min(0).with_value_max(6).with_value_step(0.01),
        e::numeric("small_move_detection_min", access::STATE_SET).with_unit("m").with_description("Small move detection min distance").with_value_min(0).with_value_max(6).with_value_step(0.01),
        e::numeric("breath_detection_max", access::STATE_SET).with_unit("m").with_description("Breath detection max distance").with_value_min(0).with_value_max(6).with_value_step(0.01),
        e::numeric("breath_detection_min", access::STATE_SET).with_unit("m").with_description("Breath detection min distance").with_value_min(0).with_value_max(6).with_value_step(0.01),
        e::numeric("move_sensitivity", access::STATE_SET).with_description("Move sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("breath_sensitivity", access::STATE_SET).with_description("Breath sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("small_move_sensitivity", access::STATE_SET).with_description("Small Move sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, (), #{ from: |v, meta| {
                let s = switch v { 0 => "none", 1 => "presence", 2 => "peaceful", 3 => "small_movement", 4 => "large_movement",
                    _ => throw "Cannot read properties of undefined (reading '0')" };
                #{ presence: s != "none", presence_state: s }
            } }],
            [101, "target_distance", "divideBy100"],
            [102, "illuminance", "raw"],
            [103, "none_delay_time", "raw"],
            [104, "indicator", "onOff"],
            [107, "move_detection_max", "divideBy100"],
            [108, "move_detection_min", "divideBy100"],
            [109, "breath_detection_max", "divideBy100"],
            [110, "breath_detection_min", "divideBy100"],
            [114, "small_move_detection_max", "divideBy100"],
            [115, "small_move_detection_min", "divideBy100"],
            [116, "move_sensitivity", "raw"],
            [117, "small_move_sensitivity", "raw"],
            [118, "breath_sensitivity", "raw"],
        ]),
    ],
});
