// Modular MWM002 — 0-10V Zigbee Dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/modular.ts, "MWM002").

device(#{
    zigbee_model: ["MWM002"],
    model: "MWM002",
    vendor: "Modular",
    description: "0-10V Zigbee Dimmer",

    extend: [
        light(),
    ],
});
