// Konke LH07321 — Water detector
// Port of the zigbee-herdsman-converters definition (src/devices/konke.ts, "LH07321").

device(#{
    zigbee_model: ["LH07321"],
    model: "LH07321",
    vendor: "Konke",
    description: "Water detector",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1()],
});
