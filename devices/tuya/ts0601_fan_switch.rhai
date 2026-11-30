// Tuya TS0601_fan_switch — Fan switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_fan_switch").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_r32ctezx" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_r32ctezx" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_z5jz7wpo" },
    ],
    model: "TS0601_fan_switch",
    vendor: "Tuya",
    description: "Fan switch",
    white_label: [
        #{ vendor: "Lerlink", model: "T2-Z67/T2-W67" },
    ],

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Max ON time in seconds").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::numeric("fan_speed", access::STATE_SET).with_description("Speed off the fan").with_value_min(1).with_value_max(5).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [2, "countdown", "countdown"],
            [3, "fan_speed", #{ lookup: #{ "1": tuya::enum_(0), "2": tuya::enum_(1), "3": tuya::enum_(2), "4": tuya::enum_(3), "5": tuya::enum_(4) } }],
            [11, "power_on_behavior", #{ lookup: #{ "off": tuya::enum_(0), "on": tuya::enum_(1) } }],
        ]),
    ],
});
