// Sylvania 70552 — Smart+ LED A19 dimmable soft white
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "70552").

device(#{
    zigbee_model: ["A19 W non CEC"],
    model: "70552",
    vendor: "Sylvania",
    description: "Smart+ LED A19 dimmable soft white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
