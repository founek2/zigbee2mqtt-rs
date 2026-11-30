// Tuya TS0601_smoke_5 — Smoke sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_smoke_5").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ytibqbra" },
    ],
    model: "TS0601_smoke_5",
    vendor: "Tuya",
    description: "Smoke sensor",

    exposes: [
        e::smoke(),
        e::tamper(),
        e::battery(),
        e::binary("fault_alarm", access::STATE, true, false).with_description("Indicates whether a fault was detected"),
        e::binary("silence", access::STATE_SET, true, false).with_description("Silence the alarm"),
        e::binary("alarm", access::STATE_SET, "ON", "OFF").with_description("Enable the alarm"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "smoke", "trueFalse0"],
            [4, "tamper", "raw"],
            [11, "fault_alarm", "trueFalse1"],
            [15, "battery", "raw"],
            [16, "silence", "raw"],
            [17, "alarm", "onOff"],
        ]),
    ],
});
