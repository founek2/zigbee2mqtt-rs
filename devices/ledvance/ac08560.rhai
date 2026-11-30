// LEDVANCE AC08560 — SMART+ spot GU10 multicolor RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "AC08560").

device(#{
    zigbee_model: ["PAR16 RGBW Value"],
    model: "AC08560",
    vendor: "LEDVANCE",
    description: "SMART+ spot GU10 multicolor RGBW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
