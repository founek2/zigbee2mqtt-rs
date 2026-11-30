// Philips 8719514491342 — Hue white ambiance MR16 with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514491342").

device(#{
    zigbee_model: ["LTG003"],
    model: "8719514491342",
    vendor: "Philips",
    description: "Hue white ambiance MR16 with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
