// Philips 929003098601 — Hue Calla outdoor Pedestal
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003098601").

device(#{
    zigbee_model: ["929003098601"],
    model: "929003098601",
    vendor: "Philips",
    description: "Hue Calla outdoor Pedestal",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
