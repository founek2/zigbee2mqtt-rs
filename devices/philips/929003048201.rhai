// Philips 929003048201 — Hue white ambiance Buckram quadruple spotlight with Bluetooth (White)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003048201").

device(#{
    zigbee_model: ["929003048201_01", "929003048201_02", "929003048201_03", "929003048201_04"],
    model: "929003048201",
    vendor: "Philips",
    description: "Hue white ambiance Buckram quadruple spotlight with Bluetooth (White)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
