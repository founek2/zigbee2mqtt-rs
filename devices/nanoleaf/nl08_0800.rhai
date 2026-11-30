// Nanoleaf NL08-0800 — Smart Ivy Bulb E27
// Port of the zigbee-herdsman-converters definition (src/devices/nanoleaf.ts, "NL08-0800").

device(#{
    zigbee_model: ["NL08-0800"],
    model: "NL08-0800",
    vendor: "Nanoleaf",
    description: "Smart Ivy Bulb E27",

    extend: [
        light(),
    ],
});
