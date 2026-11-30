// Philips 915005996901 — Hue white ambiance ceiling light Enrave L with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005996901").

device(#{
    zigbee_model: ["915005996801", "915005996901", "929003574401", "929003531602"],
    model: "915005996901",
    vendor: "Philips",
    description: "Hue white ambiance ceiling light Enrave L with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
