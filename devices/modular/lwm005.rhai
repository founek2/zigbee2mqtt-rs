// Modular LWM005 — Dim Module Hue 0-10V/1-10V 150-300W
// Port of the zigbee-herdsman-converters definition (src/devices/modular.ts, "LWM005").

device(#{
    zigbee_model: ["LWM005"],
    model: "LWM005",
    vendor: "Modular",
    description: "Dim Module Hue 0-10V/1-10V 150-300W",

    extend: [
        light(),
    ],
});
