// Tuya SPM01V1-GT — Smart energy monitor for 1P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SPM01V1-GT").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_d2zfgtij" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_d2zfgtij" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_d2zfgtij" },
    ],
    model: "SPM01V1-GT",
    vendor: "Tuya",
    description: "Smart energy monitor for 1P+N system",

    exposes: [
        e::voltage(),
        e::power(),
        e::current(),
        e::numeric("power_factor", access::STATE).with_unit("%").with_description("Instantaneous measured power factor"),
        e::ac_frequency(),
        e::energy().with_description("Total forward active energy"),
        e::produced_energy().with_description("Total reverse active energy"),
        e::binary("device_locating", access::SET, "ON", "OFF").with_description("Locate device"),
        e::numeric("update_frequency", access::STATE_SET).with_unit("s").with_description("Update frequency").with_value_min(5).with_value_max(3600).with_preset("default", 30, "Default value"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [23, "produced_energy", "divideBy100"],
            [6, (), "phaseVariant3"],
            [32, "ac_frequency", "divideBy100"],
            [50, "power_factor", "raw"],
            [101, "device_locating", "onOff"],
            [102, "update_frequency", #{ divide_by: 1 }],
        ]),
    ],
});
