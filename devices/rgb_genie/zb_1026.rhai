// RGB Genie ZB-1026 — Zigbee LED dimmer controller
// Port of the zigbee-herdsman-converters definition (src/devices/rgb_genie.ts, "ZB-1026").

device(#{
    zigbee_model: ["RGBgenie ZB-1026"],
    model: "ZB-1026",
    vendor: "RGB Genie",
    description: "Zigbee LED dimmer controller",

    extend: [
        light(),
    ],
});
