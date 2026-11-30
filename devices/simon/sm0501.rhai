// SIMON SM0501 — 3 gang smart dimming switch
// Port of the zigbee-herdsman-converters definition (src/devices/simon.ts, "SM0501").

device(#{
    zigbee_model: ["SM0501"],
    model: "SM0501",
    vendor: "SIMON",
    description: "3 gang smart dimming switch",

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["center", 3], ["right", 4]] }),
        light(#{ endpoint_names: ["left", "center", "right"] }),
    ],
});
