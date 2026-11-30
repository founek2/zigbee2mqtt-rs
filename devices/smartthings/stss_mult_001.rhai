// SmartThings STSS-MULT-001 — Multipurpose sensor
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "STSS-MULT-001").

device(#{
    zigbee_model: ["PGC313"],
    model: "STSS-MULT-001",
    vendor: "SmartThings",
    description: "Multipurpose sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1()],
});
