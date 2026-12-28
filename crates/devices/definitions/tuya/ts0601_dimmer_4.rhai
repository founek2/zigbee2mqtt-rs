// Tuya TS0601_dimmer_4 — 2 gang smart dimmer module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_dimmer_4").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_bxoo2swd" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_bxoo2swd" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_tsxpl0d0" },
    ],
    model: "TS0601_dimmer_4",
    vendor: "Tuya",
    description: "2 gang smart dimmer module",
    white_label: [
        #{ vendor: "Moes", model: "ZM-105B-M", description: "2 gang smart dimmer module", fingerprint: [#{ manufacturer_name: "_TZE200_bxoo2swd" }, #{ manufacturer_name: "_TZE204_bxoo2swd" }] },
        #{ vendor: "KnockautX", model: "FMD2C018", description: "2 gang smart dimmer module", fingerprint: [#{ manufacturer_name: "_TZE200_tsxpl0d0" }] },
    ],
    endpoints: #{ l1: 1, l2: 1 },
    multi_endpoint: true,

    exposes: [
        tuya::exposes::light_brightness_with_min_max().with_endpoint("l1"),
        tuya::exposes::light_brightness_with_min_max().with_endpoint("l2"),
        tuya::exposes::countdown().with_endpoint("l1"),
        tuya::exposes::countdown().with_endpoint("l2"),
        tuya::exposes::light_type().with_endpoint("l1"),
        tuya::exposes::light_type().with_endpoint("l2"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [2, "brightness_l1", "scale0_254to0_1000"],
            [3, "min_brightness_l1", "scale0_254to0_1000"],
            [4, "light_type_l1", #{ lookup: #{ "led": tuya::enum_(0), "incandescent": tuya::enum_(1), "halogen": tuya::enum_(2) } }],
            [5, "max_brightness_l1", "scale0_254to0_1000"],
            [6, "countdown_l1", "countdown"],
            [7, "state_l2", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [8, "brightness_l2", "scale0_254to0_1000"],
            [9, "min_brightness_l2", "scale0_254to0_1000"],
            [10, "light_type_l2", #{ lookup: #{ "led": tuya::enum_(0), "incandescent": tuya::enum_(1), "halogen": tuya::enum_(2) } }],
            [11, "max_brightness_l2", "scale0_254to0_1000"],
            [12, "countdown_l2", "countdown"],
            [14, "power_on_behavior", #{ lookup: #{ "off": tuya::enum_(0), "on": tuya::enum_(1), "previous": tuya::enum_(2) } }],
        ]),
    ],
});
