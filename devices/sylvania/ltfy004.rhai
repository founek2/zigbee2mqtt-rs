// Sylvania LTFY004 — LIGHTIFY LED gardenspot mini RGB
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "LTFY004").

device(#{
    zigbee_model: ["LIGHTIFY Gardenspot RGB"],
    model: "LTFY004",
    vendor: "Sylvania",
    description: "LIGHTIFY LED gardenspot mini RGB",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color: #{ modes: ["xy", "hs"] } }),
    ],
});
