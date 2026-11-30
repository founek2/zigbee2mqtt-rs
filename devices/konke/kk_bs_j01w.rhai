// Konke KK-BS-J01W — Occupancy sensor
// Port of the zigbee-herdsman-converters definition (src/devices/konke.ts, "KK-BS-J01W").

device(#{
    zigbee_model: ["3AFE07010402100D", "3AFE08010402100D"],
    model: "KK-BS-J01W",
    vendor: "Konke",
    description: "Occupancy sensor",

    exposes: [
        e::occupancy(),
        e::battery_voltage(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1_with_timeout(), fz::battery()],
});
