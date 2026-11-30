// Konke KK-DS-J01W — Contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/konke.ts, "KK-DS-J01W").

device(#{
    zigbee_model: ["3AFE221004021015"],
    model: "KK-DS-J01W",
    vendor: "Konke",
    description: "Contact sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],
});
