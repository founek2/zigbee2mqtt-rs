// Innr OPL 130 C — Outdoor smart pedestal light colour
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "OPL 130 C").

device(#{
    zigbee_model: ["OPL 130 C"],
    model: "OPL 130 C",
    vendor: "Innr",
    description: "Outdoor smart pedestal light colour",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 555], startup: false }, color: #{ modes: ["xy", "hs"], apply_red_fix: true }, turns_off_at_brightness_1: true, power_on_behavior: false }),
    ],
});
