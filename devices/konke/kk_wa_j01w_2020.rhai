// Konke KK-WA-J01W-2020 — Water detector (2020 firmware)
// Port of the zigbee-herdsman-converters definition (src/devices/konke.ts, "KK-WA-J01W-2020").

device(#{
    zigbee_model: ["3AFE12010402102A"],
    model: "KK-WA-J01W-2020",
    vendor: "Konke",
    description: "Water detector (2020 firmware)",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3300 } })],
});
