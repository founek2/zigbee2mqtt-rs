// Philips 5309230P6 — Hue White ambiance Runner double spotlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5309230P6").

device(#{
    zigbee_model: ["5309230P6", "5309231P6", "929003045701_01", "929003045701_02"],
    model: "5309230P6",
    vendor: "Philips",
    description: "Hue White ambiance Runner double spotlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
