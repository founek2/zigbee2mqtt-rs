// Philips 5309331P6 — Hue White ambiance Runner triple spotlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5309331P6").

device(#{
    zigbee_model: ["5309331P6", "5309330P6", "929003046301_03", "929003046301_02", "929003046301_01"],
    model: "5309331P6",
    vendor: "Philips",
    description: "Hue White ambiance Runner triple spotlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
