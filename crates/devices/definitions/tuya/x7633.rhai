// Xenon Smart X7633 — Natural gas detector
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "X7633").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_0corc0ph" },
    ],
    model: "X7633",
    vendor: "Xenon Smart",
    description: "Natural gas detector",
    white_label: [
        #{ vendor: "Zorro Alert", model: "JT-ZL2010Z", description: "Combustible gas detector", fingerprint: [#{ manufacturer_name: "_TZE204_0corc0ph" }] },
    ],

    exposes: [
        e::gas(),
        e::binary("preheat", access::STATE, true, false).with_description("Indicates sensor preheat is active"),
        tuya::exposes::fault_alarm(),
        e::binary("fault", access::STATE, true, false).with_description("Indicates whether a general fault was detected"),
        e::binary("serious_fault", access::STATE, true, false).with_description("Indicates whether a serious fault was detected"),
        e::binary("sensor_fault", access::STATE, true, false).with_description("Indicates whether a sensor fault was detected"),
        e::binary("probe_fault", access::STATE, true, false).with_description("Indicates whether a probe fault was detected"),
        e::binary("power_fault", access::STATE, true, false).with_description("Indicates whether a power fault was detected"),
        e::binary("end_of_life", access::STATE, true, false).with_description("Indicates whether the sensor has reached its end of life and should be replaced"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "gas", "trueFalseEnum0"],
            [10, "preheat", "raw"],
            // fault bitmap; fault_alarm when any bit is set
            [11, (), #{ from: |v, meta| #{
                fault_alarm: v != 0,
                fault: (v & 1) != 0,
                serious_fault: (v & 2) != 0,
                sensor_fault: (v & 4) != 0,
                probe_fault: (v & 8) != 0,
                power_fault: (v & 16) != 0,
            } }],
            [12, "end_of_life", "trueFalseInvert"],
        ]),
    ],
});
