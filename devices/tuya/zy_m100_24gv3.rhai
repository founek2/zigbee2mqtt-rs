// Tuya ZY-M100-24GV3 — 24G MmWave radar human presence motion sensor (added distance switch)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZY-M100-24GV3").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ya4ft0w4" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ya4ft0w4" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_gkfbdvyx" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_gkfbdvyx" },
    ],
    model: "ZY-M100-24GV3",
    vendor: "Tuya",
    description: "24G MmWave radar human presence motion sensor (added distance switch)",

    exposes: |device, options| {
        let exposes = [
            e::enum_("state", access::STATE, ["none", "presence", "move"]).with_description("Presence state sensor"),
            e::binary("presence", access::STATE, true, false).with_description("Occupancy"),
            e::numeric("distance", access::STATE).with_unit("m").with_description("Target distance"),
            e::binary("find_switch", access::STATE_SET, "ON", "OFF").with_description("distance switch"),
            e::illuminance().with_description("Illuminance sensor"),
            e::numeric("move_sensitivity", access::STATE_SET).with_description("Motion Sensitivity").with_value_min(1).with_value_max(10).with_value_step(1),
            e::numeric("presence_sensitivity", access::STATE_SET).with_description("Presence Sensitivity").with_value_min(1).with_value_max(10).with_value_step(1),
            e::numeric("presence_timeout", access::STATE_SET).with_unit("s").with_description("Fade time").with_value_min(1).with_value_max(15000).with_value_step(1),
        ];
        if device.manufacturer_name in ["_TZE200_gkfbdvyx", "_TZE204_gkfbdvyx"] {
            exposes += [
                e::numeric("detection_distance_min", access::STATE_SET).with_unit("m").with_description("Minimum range").with_value_min(0).with_value_max(6).with_value_step(0.5),
                e::numeric("detection_distance_max", access::STATE_SET).with_unit("m").with_description("Maximum range").with_value_min(0.5).with_value_max(9).with_value_step(0.5),
            ];
        } else {
            exposes += [
                e::numeric("detection_distance_min", access::STATE_SET).with_unit("m").with_description("Minimum range").with_value_min(0).with_value_max(8.25).with_value_step(0.75),
                e::numeric("detection_distance_max", access::STATE_SET).with_unit("m").with_description("Maximum range").with_value_min(0.75).with_value_max(9).with_value_step(0.75),
            ];
        }
        exposes
    },

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, (), #{ from: |v, meta| if v == 1 {
                #{ state: "presence", presence: true }
            } else if v == 2 {
                #{ state: "move", presence: true }
            } else {
                #{ state: "none", presence: false }
            } }],
            [2, "move_sensitivity", #{ from: |v, meta| if v == 0 { () } else { v }, to: "raw" }],
            [3, "detection_distance_min", "divideBy100"],
            [4, "detection_distance_max", "divideBy100"],
            [9, "distance", "divideBy10"],
            [101, "find_switch", "onOff"],
            [102, "presence_sensitivity", #{ from: |v, meta| if v == 0 { () } else { v }, to: "raw" }],
            [103, "illuminance", "raw"],
            [105, "presence_timeout", "raw"],
        ]),
    ],
});
