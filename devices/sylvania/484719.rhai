// Sylvania 484719 — Dimmable soft white BR30 LED flood light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "484719").

device(#{
    zigbee_model: ["iQBR30"],
    model: "484719",
    vendor: "Sylvania",
    description: "Dimmable soft white BR30 LED flood light bulb",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
