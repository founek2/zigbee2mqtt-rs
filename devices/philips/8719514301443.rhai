// Philips 8719514301443 — Hue White Ambiance B22 filament screw globe
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514301443").

device(#{
    zigbee_model: ["LTA006"],
    model: "8719514301443",
    vendor: "Philips",
    description: "Hue White Ambiance B22 filament screw globe",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [222, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
