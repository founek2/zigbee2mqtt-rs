// Light Solutions 200403V2-B — Mini dimmer 200W
// Port of the zigbee-herdsman-converters definition (src/devices/lightsolutions.ts, "200403V2-B").

device(#{
    zigbee_model: ["91-947"],
    model: "200403V2-B",
    vendor: "Light Solutions",
    description: "Mini dimmer 200W",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
