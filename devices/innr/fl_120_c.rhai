// Innr FL 120 C — Color Flex LED strip
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "FL 120 C").

device(#{
    zigbee_model: ["FL 120 C"],
    model: "FL 120 C",
    vendor: "Innr",
    description: "Color Flex LED strip",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], apply_red_fix: true }, power_on_behavior: false, turns_off_at_brightness_1: true }),
    ],
});
