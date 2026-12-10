// Tuya TS0601_fan_5_levels_and_light_switch — Fan with 5 levels & light switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_fan_5_levels_and_light_switch").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_lawxy9e2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_lawxy9e2" },
    ],
    model: "TS0601_fan_5_levels_and_light_switch",
    vendor: "Tuya",
    description: "Fan with 5 levels & light switch",
    white_label: [
        #{ vendor: "Liwokit", model: "Fan+Light-01" },
    ],

    exposes: [
        e::fan().with_state("state", access::STATE_SET).with_speed(1, 5, access::STATE_SET),
        e::binary("status_indication", access::STATE_SET, "ON", "OFF").with_description("Light switch"),
        e::enum_("power_on_behavior", access::STATE_SET, ["OFF", "ON"]).with_label("Power-on behavior").with_description("Fan On Off").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [3, "speed", #{ lookup: #{ "1": tuya::enum_(0), "2": tuya::enum_(1), "3": tuya::enum_(2), "4": tuya::enum_(3), "5": tuya::enum_(4) }, fallback: "5" }],
            [11, "power_on_behavior", #{ lookup: #{ "OFF": tuya::enum_(0), "ON": tuya::enum_(1) } }],
            [5, "status_indication", "onOff"],
        ]),
    ],
});
