// Aurora Lighting AU-A1ZBDWS — Magnetic door & window contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1ZBDWS").

device(#{
    zigbee_model: ["WindowSensor51AU"],
    model: "AU-A1ZBDWS",
    vendor: "Aurora Lighting",
    description: "Magnetic door & window contact sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],
});
