// GISE GSKS-ZB — Smoke sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "GSKS-ZB").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_qcasmfan" },
    ],
    model: "GSKS-ZB",
    vendor: "GISE",
    description: "Smoke sensor",

    exposes: [
        e::battery(),
        e::tamper(),
        e::smoke(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "smoke", "trueFalse0"],
            [4, "tamper", "raw"],
            [15, "battery", "raw"],
        ]),
    ],
});
