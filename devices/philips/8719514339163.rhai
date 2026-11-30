// Philips 8719514339163 — Hue white ambiance Buckram quadruple spotlight with Bluetooth (Black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514339163").

device(#{
    zigbee_model: ["929003048301_01", "929003048301_02", "929003048301_03", "929003048301_04"],
    model: "8719514339163",
    vendor: "Philips",
    description: "Hue white ambiance Buckram quadruple spotlight with Bluetooth (Black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
