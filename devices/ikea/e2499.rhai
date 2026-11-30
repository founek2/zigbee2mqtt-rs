// IKEA E2499 — VARMBLIXT table/wall lamp, color/white spectrum, 180 lm (Matter)
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E2499").

device(#{
    zigbee_model: ["VARMBLIXT table/wall lamp"],
    model: "E2499",
    vendor: "IKEA",
    description: "VARMBLIXT table/wall lamp, color/white spectrum, 180 lm (Matter)",

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], apply_red_fix: false, enhanced_hue: false }, turns_off_at_brightness_1: true, level_config: #{ features: ["on_off_transition_time", "execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
