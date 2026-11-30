// Philips 871951433908 — Hue white ambiance Buckram double spotlight with Bluetooth (black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "871951433908").

device(#{
    zigbee_model: ["929003047901_01", "929003047901_02"],
    model: "871951433908",
    vendor: "Philips",
    description: "Hue white ambiance Buckram double spotlight with Bluetooth (black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
