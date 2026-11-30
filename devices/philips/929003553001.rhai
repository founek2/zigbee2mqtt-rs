// Philips 929003553001 — Hue outdoor Resonate downward wall lamp
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003553001").

device(#{
    zigbee_model: ["929003553001"],
    model: "929003553001",
    vendor: "Philips",
    description: "Hue outdoor Resonate downward wall lamp",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
