// Viessmann 7377019 — ViCare CO2, temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/viessmann.ts, "7377019").

device(#{
    zigbee_model: ["7377019"],
    model: "7377019",
    vendor: "Viessmann",
    description: "ViCare CO2, temperature and humidity sensor",

    exposes: [
        e::battery(),
        e::co2(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::co2(), fz::temperature(), fz::humidity(), fz::battery()],
});
