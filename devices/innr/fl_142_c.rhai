// Innr FL 142 C — Color Flex LED strip 4m 2000lm
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "FL 142 C").

device(#{
    zigbee_model: ["FL 142 C"],
    model: "FL 142 C",
    vendor: "Innr",
    description: "Color Flex LED strip 4m 2000lm",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [150, 500], startup: false }, color: #{ modes: ["xy", "hs"] }, power_on_behavior: false }),
    ],
});
