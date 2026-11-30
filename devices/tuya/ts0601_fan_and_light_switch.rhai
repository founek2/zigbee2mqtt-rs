// Tuya TS0601_fan_and_light_switch — Fan & light switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_fan_and_light_switch").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_hmqzfqml" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_qanl25yu" },
    ],
    model: "TS0601_fan_and_light_switch",
    vendor: "Tuya",
    description: "Fan & light switch",
    white_label: [
        #{ vendor: "Liwokit", model: "Fan+Light-01" },
    ],

    exposes: [
        e::binary("status_indication", access::STATE_SET, "ON", "OFF").with_description("Light switch"),
        e::switch_().set_access("state", access::STATE_SET),
        e::enum_("power_on_behavior", access::STATE_SET, ["OFF", "ON"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::enum_("fan_speed", access::STATE_SET, ["minimum", "medium", "maximum"]).with_description("Speed of the fan"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [101, "fan_speed", #{ lookup: #{ "minimum": tuya::enum_(0), "medium": tuya::enum_(1), "maximum": tuya::enum_(2) } }],
            [11, "power_on_behavior", #{ lookup: #{ "OFF": tuya::enum_(0), "ON": tuya::enum_(1) } }],
            [5, "status_indication", "onOff"],
        ]),
    ],
});
