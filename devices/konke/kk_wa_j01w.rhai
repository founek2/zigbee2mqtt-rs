// Konke KK-WA-J01W — Water detector
// Port of the zigbee-herdsman-converters definition (src/devices/konke.ts, "KK-WA-J01W").

device(#{
    zigbee_model: ["3AFE21100402102A", "3AFE22010402102A"],
    model: "KK-WA-J01W",
    vendor: "Konke",
    description: "Water detector",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::battery()],
});
