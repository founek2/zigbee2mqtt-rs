// Philips 92900336667 — Hue white ambiance GU10 with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "92900336667").

device(#{
    zigbee_model: ["929003807901_01", "929003807901_02", "929003807901_03"],
    model: "92900336667",
    vendor: "Philips",
    description: "Hue white ambiance GU10 with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
