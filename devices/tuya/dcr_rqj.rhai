// Tuya DCR-RQJ — Carbon monoxide sensor gas leak detector
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "DCR-RQJ").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_iuk8kupi" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_iuk8kupi" },
    ],
    model: "DCR-RQJ",
    vendor: "Tuya",
    description: "Carbon monoxide sensor gas leak detector",

    exposes: [
        e::gas(),
        e::numeric("gas_value", access::STATE).with_unit("LEL %").with_description("Measured gas concentration"),
        e::carbon_monoxide(),
        e::numeric("co", access::STATE).with_label("CO").with_unit("ppm").with_description("The measured CO (carbon monoxide) value"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "gas", "trueFalseEnum0"],
            [2, "gas_value", "divideBy1000"],
            [18, "carbon_monoxide", "trueFalseEnum0"],
            [19, "co", "divideBy100"],
        ]),
    ],
});
