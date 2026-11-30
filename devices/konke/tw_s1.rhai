// Konke TW-S1 — Photoelectric smoke detector
// Port of the zigbee-herdsman-converters definition (src/devices/konke.ts, "TW-S1").

device(#{
    zigbee_model: ["3AFE010104020028", "LH05121"],
    model: "TW-S1",
    vendor: "Konke",
    description: "Photoelectric smoke detector",

    exposes: [
        e::smoke(),
        e::battery_low(),
    ],

    from_zigbee: [fz::ias_smoke_alarm_1()],
});
