// SuperLED 70012 — SÄVY NUPPI, Zigbee LED-dimmer, triac, 5-200W
// Port of the zigbee-herdsman-converters definition (src/devices/superled.ts, "70012").

device(#{
    zigbee_model: ["70012"],
    model: "70012",
    vendor: "SuperLED",
    description: "SÄVY NUPPI, Zigbee LED-dimmer, triac, 5-200W",

    extend: [
        light(#{ power_on_behavior: false, effect: false }),
    ],
});
