// Philips 915005916901 — Philips Hue white ambiance pillar double spot (2 spot) with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005916901").

device(#{
    zigbee_model: ["5633231P6"],
    model: "915005916901",
    vendor: "Philips",
    description: "Philips Hue white ambiance pillar double spot (2 spot) with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
