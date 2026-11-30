// Homcloud HY-SZLUMPIR — PIR sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "HY-SZLUMPIR").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_oc7xqqbs" },
    ],
    model: "HY-SZLUMPIR",
    vendor: "Homcloud",
    description: "PIR sensor",

    exposes: [
        e::occupancy(),
        e::illuminance(),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "occupancy", "trueFalse0"],
            [4, "battery", "raw"],
            [101, "illuminance", "raw"],
        ]),
    ],
});
