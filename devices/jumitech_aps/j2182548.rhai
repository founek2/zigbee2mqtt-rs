// JUMITECH APS J2182548 — Zigbee AC phase-cut dimmer single-line
// Port of the zigbee-herdsman-converters definition (src/devices/jumitech.ts, "J2182548").

device(#{
    zigbee_model: ["J2182548"],
    model: "J2182548",
    vendor: "JUMITECH APS",
    description: "Zigbee AC phase-cut dimmer single-line",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
