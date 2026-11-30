// Salus Controls WLS600 — Water leakage sensor
// Port of the zigbee-herdsman-converters definition (src/devices/salus_controls.ts, "WLS600").

device(#{
    zigbee_model: ["WLS600"],
    model: "WLS600",
    vendor: "Salus Controls",
    description: "Water leakage sensor",
    ota: true,

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1()],
});
