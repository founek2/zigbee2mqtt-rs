// Tuya TS0601_smoke_4 — Smoke sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_smoke_4").

device(#{
    zigbee_model: ["5p1vj8r"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_t5p1vj8r" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_uebojraa" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_vzekyi4c" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_yh7aoahi" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_dq1mfjug" },
    ],
    model: "TS0601_smoke_4",
    vendor: "Tuya",
    description: "Smoke sensor",

    exposes: [
        e::smoke(),
        e::battery(),
        e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "smoke", "trueFalse0"],
            [14, "battery_state", "batteryState"],
            [15, "battery", "raw"],
        ]),
    ],
});
