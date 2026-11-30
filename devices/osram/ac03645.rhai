// OSRAM AC03645 — LIGHTIFY LED CLA60 E27 RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC03645").

device(#{
    zigbee_model: ["CLA60 RGBW OSRAM"],
    model: "AC03645",
    vendor: "OSRAM",
    description: "LIGHTIFY LED CLA60 E27 RGBW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 526], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
