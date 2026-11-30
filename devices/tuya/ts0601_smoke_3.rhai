// Tuya TS0601_smoke_3 — Photoelectric smoke detector
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_smoke_3").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ux5v4dbd" },
    ],
    model: "TS0601_smoke_3",
    vendor: "Tuya",
    description: "Photoelectric smoke detector",
    white_label: [
        #{ vendor: "KnockautX", model: "SMOAL024" },
    ],

    exposes: [
        e::smoke(),
        e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "smoke", "trueFalse0"],
            [14, "battery_state", "batteryState"],
        ]),
    ],
});
