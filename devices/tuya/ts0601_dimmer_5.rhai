// Tuya TS0601_dimmer_5 — 1 gang smart dimmer module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_dimmer_5").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_dcnsggvz" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_dcnsggv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_dcnsggvz" },
    ],
    model: "TS0601_dimmer_5",
    vendor: "Tuya",
    description: "1 gang smart dimmer module",
    white_label: [
        #{ vendor: "Moes", model: "MS-105-M" },
    ],

    exposes: [
        e::light().with_brightness().with_min_brightness().with_max_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET).set_access("min_brightness", access::STATE_SET).set_access("max_brightness", access::STATE_SET),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::enum_("light_type", access::STATE_SET, ["led", "incandescent", "halogen"]).with_description("Type of light attached to the device"),
        e::enum_("switch_type", access::ALL, ["toggle", "state", "momentary"]).with_description("Type of the switch").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [2, "brightness", "scale0_254to0_1000"],
            [3, "min_brightness", "scale0_254to0_1000"],
            [4, "light_type", #{ lookup: #{ "led": tuya::enum_(0), "incandescent": tuya::enum_(1), "halogen": tuya::enum_(2) } }],
            [4, "light_type", "lightType"],
            [5, "max_brightness", "scale0_254to0_1000"],
            [6, "countdown", "countdown"],
            [14, "power_on_behavior", #{ lookup: #{ "off": tuya::enum_(0), "on": tuya::enum_(1), "previous": tuya::enum_(2) } }],
            [57, "switch_type", #{ lookup: #{ "toggle": tuya::enum_(0), "state": tuya::enum_(1), "momentary": tuya::enum_(2) } }],
        ]),
    ],
});
