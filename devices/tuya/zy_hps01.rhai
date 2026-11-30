// Tuya ZY_HPS01 — mmWave radar 5.8GHz
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZY_HPS01").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ex3rcdha" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_lbbg34rj" },
    ],
    model: "ZY_HPS01",
    vendor: "Tuya",
    description: "mmWave radar 5.8GHz",
    white_label: [
        #{ vendor: "Nova Digital", model: "ZTS-MM", description: "mmWave radar 5.8GHz", fingerprint: [#{ manufacturer_name: "_TZE204_lbbg34rj" }] },
    ],

    exposes: [
        e::illuminance(),
        e::occupancy(),
        e::numeric("presence_timeout", access::STATE_SET).with_unit("s").with_description("Presence timeout").with_value_min(0).with_value_max(180).with_value_step(1),
        e::numeric("move_sensitivity", access::STATE_SET).with_description("sensitivity of the radar").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("move_minimum_range", access::STATE_SET).with_unit("cm").with_description("Movement minimum range").with_value_min(0).with_value_max(600).with_value_step(10),
        e::numeric("move_maximum_range", access::STATE_SET).with_unit("cm").with_description("Movement maximum range").with_value_min(0).with_value_max(600).with_value_step(10),
        e::numeric("breath_sensitivity", access::STATE_SET).with_description("Breath sensitivity of the radar").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("breath_minimum_range", access::STATE_SET).with_unit("cm").with_description("Breath minimum range").with_value_min(0).with_value_max(600).with_value_step(10),
        e::numeric("breath_maximum_range", access::STATE_SET).with_unit("cm").with_description("Breath maximum range").with_value_min(0).with_value_max(600).with_value_step(10),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [12, "illuminance", "raw"],
            [101, "occupancy", "trueFalse0"],
            [104, "presence_timeout", "raw"],
            [105, "move_sensitivity", "raw"],
            [107, "breath_sensitivity", "raw"],
            [109, "move_maximum_range", "raw"],
            [110, "move_minimum_range", "raw"],
            [111, "breath_maximum_range", "raw"],
            [112, "breath_minimum_range", "raw"],
        ]),
    ],
});
