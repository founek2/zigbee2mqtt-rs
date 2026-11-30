// Philips 8719514339125 — Hue white ambiance Buckram triple spotlight with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514339125").

device(#{
    zigbee_model: ["929003048101_01", "929003048101_02", "929003048101_03"],
    model: "8719514339125",
    vendor: "Philips",
    description: "Hue white ambiance Buckram triple spotlight with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
