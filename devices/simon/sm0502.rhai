// SIMON SM0502 — i7 2-gang smart dimming switch
// Port of the zigbee-herdsman-converters definition (src/devices/simon.ts, "SM0502").

device(#{
    zigbee_model: ["SM0502"],
    model: "SM0502",
    vendor: "SIMON",
    description: "i7 2-gang smart dimming switch",

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2]] }),
        light(#{ endpoint_names: ["left", "right"] }),
    ],
});
