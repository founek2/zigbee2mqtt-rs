// Philips 929003046201 — Hue White Ambiance Runner triple spotlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003046201").

device(#{
    zigbee_model: ["929003046201_01", "929003046201_02", "929003046201_03"],
    model: "929003046201",
    vendor: "Philips",
    description: "Hue White Ambiance Runner triple spotlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
