// Namron 4512739 — Zigbee dimmer TW 400W
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512739").

device(#{
    zigbee_model: ["4512739"],
    model: "4512739",
    vendor: "Namron",
    description: "Zigbee dimmer TW 400W",
    ota: true,

    extend: [
        light(#{ configure_reporting: true, color_temp: #{ range: [160, 450] } }),
        electricity_meter(),
    ],
});
