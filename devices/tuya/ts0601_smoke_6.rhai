// Tuya TS0601_smoke_6 — Smoke sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_smoke_6").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ntcy3xu1" },
    ],
    model: "TS0601_smoke_6",
    vendor: "Tuya",
    description: "Smoke sensor",

    exposes: [
        e::smoke(),
        e::tamper(),
        e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "smoke", "trueFalse0"],
            [4, "tamper", "raw"],
            [14, "battery_state", "batteryState"],
        ]),
    ],
});
