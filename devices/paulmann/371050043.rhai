// Paulmann 371050043 — Solar LED house number light
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "371050043").

device(#{
    zigbee_model: ["371050043"],
    model: "371050043",
    vendor: "Paulmann",
    description: "Solar LED house number light",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
