// Philips 929003498601 — Play gradient lightstrip for PC (32-34)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003498601").

device(#{
    zigbee_model: ["LXC006"],
    model: "929003498601",
    vendor: "Philips",
    description: "Play gradient lightstrip for PC (32-34)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
