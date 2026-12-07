// Tuya TS0601_fan_5_levels_and_light_5_levels — Fan with 5 levels and light with 5 levels
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_fan_5_levels_and_light_5_levels").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_ikul00sx" },
    ],
    model: "TS0601_fan_5_levels_and_light_5_levels",
    vendor: "Tuya",
    description: "Fan with 5 levels and light with 5 levels",

    exposes: [
        e::light().with_brightness(),
        e::binary("fan_state", access::STATE_SET, "ON", "OFF").with_description("Fan on/off"),
        e::numeric("fan_speed", access::STATE_SET).with_description("Fan speed (1=slowest, 5=fastest)").with_value_min(1).with_value_max(5).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "fan_state", "onOff"],
            [6, "fan_speed", #{ lookup: #{ "1": 300, "2": 410, "3": 520, "4": 650, "5": 1000 } }],
            [104, "state", "onOff"],
            [105, "brightness", #{ from: |v, meta| if v <= 300 { 51 } else if v <= 410 { 102 } else if v <= 520 { 153 } else if v <= 650 { 203 } else { 254 }, to: |v, meta| if v <= 25 { 300 } else if v <= 76 { 410 } else if v <= 127 { 520 } else if v <= 178 { 650 } else { 1000 } }],
        ]),
    ],
});
