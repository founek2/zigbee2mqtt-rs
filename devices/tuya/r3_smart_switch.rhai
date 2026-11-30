// Tuya R3 Smart Switch — Circuit Breaker/Switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "R3 Smart Switch").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_hiith90n" },
    ],
    model: "R3 Smart Switch",
    vendor: "Tuya",
    description: "Circuit Breaker/Switch",

    exposes: [
        e::switch_(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [16, "state", "onOff"],
        ]),
    ],
});
