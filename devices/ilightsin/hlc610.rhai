// iLightsIn HLC610 — 1-10V dimming LED controller
// Port of the zigbee-herdsman-converters definition (src/devices/ilightsin.ts, "HLC610").

device(#{
    zigbee_model: ["053"],
    model: "HLC610",
    vendor: "iLightsIn",
    description: "1-10V dimming LED controller",

    extend: [
        light(),
    ],
});
