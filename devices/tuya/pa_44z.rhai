// Tuya PA-44Z — Photoelectric smoke detector
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "PA-44Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_m9skfctm" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_rccxox8p" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_rccxox8p" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_rccxox8p" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_qvzsq3s2" },
    ],
    model: "PA-44Z",
    vendor: "Tuya",
    description: "Photoelectric smoke detector",

    exposes: [
        e::smoke(),
        e::battery(),
        e::binary("silence", access::STATE_SET, true, false).with_description("Silence the alarm"),
        e::binary("test", access::STATE, true, false).with_description("Indicates whether the device is being tested"),
        e::numeric("smoke_concentration", access::STATE).with_unit("ppm").with_description("Parts per million of smoke detected"),
        e::binary("device_fault", access::STATE, true, false).with_description("Indicates a fault with the device"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "smoke", "trueFalse0"],
            [2, "smoke_concentration", "divideBy10"],
            [11, "device_fault", "raw"],
            [15, "battery", "raw"],
            [16, "silence", "raw"],
            [101, "test", "raw"],
        ]),
    ],
});
