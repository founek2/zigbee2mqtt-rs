// NEO NAS-PS09B2 — Human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "NAS-PS09B2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_kyhbrfyl" },
    ],
    model: "NAS-PS09B2",
    vendor: "NEO",
    description: "Human presence sensor",

    exposes: [
        e::occupancy(),
        e::enum_("human_motion_state", access::STATE, ["none", "small", "large"]).with_description("Human Motion State"),
        e::numeric("departure_delay", access::STATE_SET).with_unit("s").with_description("Presence Time").with_value_min(3).with_value_max(600).with_value_step(1),
        e::numeric("radar_range", access::STATE_SET).with_unit("cm").with_description("Motion Range Detection").with_value_min(150).with_value_max(600).with_value_step(75),
        e::numeric("radar_sensitivity", access::STATE_SET).with_description("Motion Detection Sensitivity").with_value_min(0).with_value_max(7).with_value_step(1),
        e::numeric("presence_sensitivity", access::STATE_SET).with_description("Motionless Detection Sensitivity").with_value_min(0).with_value_max(7).with_value_step(1),
        e::numeric("dis_current", access::STATE).with_label("Current distance").with_unit("cm").with_description("Current Distance of Detected Motion").with_value_min(0).with_value_max(1000).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "occupancy", "trueFalse1"],
            [11, "human_motion_state", #{ lookup: #{ "none": 0, "small": 1, "large": 2 } }],
            [12, "departure_delay", "raw"],
            [13, "radar_range", "raw"],
            [15, "radar_sensitivity", "raw"],
            [16, "presence_sensitivity", "raw"],
            [19, "dis_current", "raw"],
        ]),
    ],
});
