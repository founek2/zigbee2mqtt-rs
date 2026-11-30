// Salus Controls SW600 — Door or window contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/salus_controls.ts, "SW600").

device(#{
    zigbee_model: ["SW600"],
    model: "SW600",
    vendor: "Salus Controls",
    description: "Door or window contact sensor",
    ota: true,

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1()],
});
