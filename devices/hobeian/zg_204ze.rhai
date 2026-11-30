// HOBEIAN ZG-204ZE — 10G mw motion detection
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-204ZE").

device(#{
    zigbee_model: ["ZG-204ZE"],
    fingerprint: [
        #{ model_id: "CK-BL702-MWS-01(7016)", manufacturer_name: "ZG-204ZE" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_cq8lu23i" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_4pm4pekt" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_y8jijhba" },
    ],
    model: "ZG-204ZE",
    vendor: "HOBEIAN",
    description: "10G mw motion detection",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::illuminance(),
        e::battery(),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Motion keep time").with_value_min(0).with_value_max(28800).with_value_step(1),
        e::binary("indicator", access::STATE_SET, "ON", "OFF").with_description("LED indicator mode"),
        e::numeric("motion_detection_sensitivity", access::STATE_SET).with_description("The larger the value, the more sensitive it is (refresh and update only while active)").with_value_min(0).with_value_max(19).with_value_step(1),
        e::numeric("illuminance_interval", access::STATE_SET).with_unit("minutes").with_description("Light sensing sampling(refresh and update only while active)").with_value_min(1).with_value_max(720).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [102, "fading_time", "raw"],
            [2, "motion_detection_sensitivity", "raw"],
            [108, "indicator", "onOff"],
            [110, "battery", "raw"],
            [106, "illuminance", "raw"],
            [107, "illuminance_interval", "raw"],
        ]),
    ],
});
