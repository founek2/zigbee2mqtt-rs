// Iris iL03_1 — Smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/iris.ts, "iL03_1").

device(#{
    zigbee_model: ["1113-S"],
    model: "iL03_1",
    vendor: "Iris",
    description: "Smart plug",

    extend: [
        on_off(),
        force_power_source("Mains (single phase)"),
    ],
});
