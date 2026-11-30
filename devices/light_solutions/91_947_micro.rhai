// Light Solutions 91-947-micro — Micro dimmer 200W
// Port of the zigbee-herdsman-converters definition (src/devices/lightsolutions.ts, "91-947-micro").

device(#{
    zigbee_model: ["91-947-micro"],
    model: "91-947-micro",
    vendor: "Light Solutions",
    description: "Micro dimmer 200W",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
