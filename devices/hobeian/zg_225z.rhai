// HOBEIAN ZG-225Z — Gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-225Z").

device(#{
    zigbee_model: ["ZG-225Z"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_8isdky6j" },
        #{ model_id: "TS0225", manufacturer_name: "_TZE200_p6fuhvez" },
        #{ model_id: "TS0225", manufacturer_name: "_TZE200_aj0oxo1i" },
    ],
    model: "ZG-225Z",
    vendor: "HOBEIAN",
    description: "Gas sensor",

    exposes: [
        e::gas(),
        e::numeric("gas_value", access::STATE).with_unit("ppm").with_description("Measured gas concentration"),
        e::enum_("sensitivity", access::STATE_SET, ["low", "medium", "high"]).with_description("Gas sensor sensitivity"),
        e::enum_("ring", access::STATE_SET, ["ring1", "ring2"]).with_description("Ring"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "gas", "trueFalse0"],
            [2, "gas_value", "raw"],
            [101, "sensitivity", #{ lookup: #{ "low": tuya::enum_(0), "medium": tuya::enum_(1), "high": tuya::enum_(2) } }],
            [6, "ring", #{ lookup: #{ "ring1": tuya::enum_(0), "ring2": tuya::enum_(1) } }],
        ]),
    ],
});
