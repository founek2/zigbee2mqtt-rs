// QA QADZ1LR — 1 channel long range dimmer module
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QADZ1LR").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_brx4eku5" },
    ],
    model: "QADZ1LR",
    vendor: "QA",
    description: "1 channel long range dimmer module",

    exposes: [
        e::light().with_brightness().with_min_brightness().with_max_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET).set_access("min_brightness", access::STATE_SET).set_access("max_brightness", access::STATE_SET),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]),
        e::switch_type().with_access(access::STATE_SET).with_description("Type of the external switch").with_category("config"),
        e::numeric("dimming_time", access::STATE_SET).with_unit("s").with_description("Dimming transition time").with_category("config").with_value_min(5).with_value_max(15),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [2, "brightness", "scale0_254to0_1000"],
            [3, "min_brightness", "scale0_254to0_1000"],
            [5, "max_brightness", "scale0_254to0_1000"],
            [6, "countdown", "countdown"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [101, "switch_type", #{ lookup: #{ "toggle": tuya::enum_(0), "momentary": tuya::enum_(1) } }],
            [102, "dimming_time", "raw"],
        ]),
    ],
});
