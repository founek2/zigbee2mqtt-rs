// Innr FL 140 C — Color Flex LED strip 4m 1200lm
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "FL 140 C").

device(#{
    zigbee_model: ["FL 140 C"],
    model: "FL 140 C",
    vendor: "Innr",
    description: "Color Flex LED strip 4m 1200lm",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], apply_red_fix: true }, turns_off_at_brightness_1: true, power_on_behavior: false }),
    ],
});
