// Philips 929003047801 — Hue white ambiance Buckram double spotlight with Bluetooth (white)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003047801").

device(#{
    zigbee_model: ["929003047801_01", "929003047801_02"],
    model: "929003047801",
    vendor: "Philips",
    description: "Hue white ambiance Buckram double spotlight with Bluetooth (white)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
