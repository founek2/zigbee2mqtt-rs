// OSRAM AC03647 — SMART+ LED CLASSIC E27 RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC03647").

device(#{
    zigbee_model: ["CLA60 RGBW Z3"],
    model: "AC03647",
    vendor: "OSRAM",
    description: "SMART+ LED CLASSIC E27 RGBW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 526], startup: false }, color: #{ modes: ["hs"] } }),
    ],
});
