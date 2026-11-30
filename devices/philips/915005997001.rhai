// Philips 915005997001 — Hue white ambiance ceiling light Enrave XL with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005997001").

device(#{
    zigbee_model: ["915005997001", "915005997101"],
    model: "915005997001",
    vendor: "Philips",
    description: "Hue white ambiance ceiling light Enrave XL with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
