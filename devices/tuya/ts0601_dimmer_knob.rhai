// Tuya TS0601_dimmer_knob — Zigbee smart knob dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_dimmer_knob").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_p0gzbqct" },
    ],
    model: "TS0601_dimmer_knob",
    vendor: "Tuya",
    description: "Zigbee smart knob dimmer",
    white_label: [
        #{ vendor: "Moes", model: "WS-SY-EURD" },
        #{ vendor: "Moes", model: "WS-SY-EURD-WH-MS" },
    ],

    exposes: [
        e::light().with_brightness().with_min_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET).set_access("min_brightness", access::STATE_SET),
        e::enum_("light_type", access::STATE_SET, ["led", "incandescent", "halogen"]).with_description("Type of light attached to the device"),
        e::enum_("indicator_mode", access::ALL, ["none", "relay", "pos"]).with_description("Mode of the indicator light").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [2, "brightness", "scale0_254to0_1000"],
            [3, "min_brightness", "scale0_254to0_1000"],
            [4, "light_type", "lightType"],
            [21, "indicator_mode", #{ lookup: #{ "none": 0, "relay": 1, "pos": 2 } }],
        ]),
    ],
});
