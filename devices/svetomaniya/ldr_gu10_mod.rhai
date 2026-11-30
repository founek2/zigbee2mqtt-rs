// Svetomaniya LDR-GU10-Mod — Smart light Ledron LDR-GU10 with new firmware
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "LDR-GU10-Mod").

device(#{
    zigbee_model: ["LDR-GU10-Mod"],
    model: "LDR-GU10-Mod",
    vendor: "Svetomaniya",
    description: "Smart light Ledron LDR-GU10 with new firmware",
    ota: true,

    extend: [
        custom_cluster("genLevelCtrl", 8, #{ "minLevel": #{ id: 61442, type: 32 }, "maxLevel": #{ id: 61443, type: 32 } }),
        custom_cluster("lightingColorCtrl", 768, #{ "startUpColorTemperature": #{ id: 16400, type: 33 } }),
        light(#{ color_temp: #{ range: [153, 500] }, turns_off_at_brightness_1: true, level_config: #{ features: ["on_transition_time", "off_transition_time", "execute_if_off", "on_level", "current_level_startup"] }, configure_reporting: true }),
        numeric(#{ name: "min_level", cluster: "genLevelCtrl", attribute: "minLevel", description: "Minimum value of level", value_min: 1, value_max: 254 }),
        numeric(#{ name: "max_level", cluster: "genLevelCtrl", attribute: "maxLevel", description: "Maximum value of level", value_min: 1, value_max: 254 }),
    ],
});
