// Svetomaniya LF101W2-Mod — Smart light RGBW Ledron LF101W2 with new firmware
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "LF101W2-Mod").

device(#{
    zigbee_model: ["LF101W2-Mod"],
    model: "LF101W2-Mod",
    vendor: "Svetomaniya",
    description: "Smart light RGBW Ledron LF101W2 with new firmware",
    ota: true,

    extend: [
        custom_cluster("genLevelCtrl", 8, #{ "minLevel": #{ id: 61442, type: 32 }, "maxLevel": #{ id: 61443, type: 32 } }),
        light(#{ color_temp: #{ range: [454, 500], startup: false }, color: #{ modes: ["xy"] }, turns_off_at_brightness1: true, level_config: #{ features: ["on_transition_time", "off_transition_time", "execute_if_off", "on_level", "current_level_startup"] }, configure_reporting: true }),
        extend(#{ exposes: [e::light_color_options()] }),
        numeric(#{ name: "min_level", cluster: "genLevelCtrl", attribute: "minLevel", description: "Minimum value of level", value_min: 1, value_max: 254 }),
        numeric(#{ name: "max_level", cluster: "genLevelCtrl", attribute: "maxLevel", description: "Maximum value of level", value_min: 1, value_max: 254 }),
    ],
});
