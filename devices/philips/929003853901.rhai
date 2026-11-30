// Philips 929003853901 — Hue white ambiance and color E26
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003853901").

device(#{
    zigbee_model: ["LTA019"],
    model: "929003853901",
    vendor: "Philips",
    description: "Hue white ambiance and color E26",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
