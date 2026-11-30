// MLI 404078 — tint Smart Socket Tower Outdoor
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404078").

device(#{
    zigbee_model: ["Power Socket"],
    model: "404078",
    vendor: "MLI",
    description: "tint Smart Socket Tower Outdoor",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
