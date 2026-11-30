// OSRAM AB35996 — Smart+ Spot GU10 Multicolor
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AB35996").

device(#{
    zigbee_model: ["PAR 16 50 RGBW - LIGHTIFY"],
    model: "AB35996",
    vendor: "OSRAM",
    description: "Smart+ Spot GU10 Multicolor",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [125, 666], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
