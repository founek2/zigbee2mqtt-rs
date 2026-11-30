// OSRAM AC16381 — SMART+ LED CLASSIC E27 RGBW V2
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC16381").

device(#{
    zigbee_model: ["CLA60 RGBW II Z3"],
    model: "AC16381",
    vendor: "OSRAM",
    description: "SMART+ LED CLASSIC E27 RGBW V2",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
