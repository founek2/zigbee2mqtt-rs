// Dowsing & Reynolds DR3000 — Antique brass double dimmer switch
// Port of the zigbee-herdsman-converters definition (src/devices/dowsing_reynolds.ts, "DR3000").

device(#{
    zigbee_model: ["DR3000"],
    model: "DR3000",
    vendor: "Dowsing & Reynolds",
    description: "Antique brass double dimmer switch",
    version: "0.0.1",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
