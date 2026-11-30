// Svetomaniya Ledron-YK-16-Mod — Ledron remote control with new firmware
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "Ledron-YK-16-Mod").

device(#{
    zigbee_model: ["Ledron-YK-16-Mod"],
    model: "Ledron-YK-16-Mod",
    vendor: "Svetomaniya",
    description: "Ledron remote control with new firmware",
    ota: true,

    extend: [
        custom_cluster("genLevelCtrl", 8, #{ "minLevel": #{ id: 2, type: 32 }, "maxLevel": #{ id: 3, type: 32 }, "nightLevel": #{ id: 61440, type: 32 } }),
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4], ["5", 5], ["6", 6], ["7", 7], ["8", 8]] }),
        battery(#{ percentage_reporting_config: #{ min: 3600, max: 14400, change: 0 } }),
        commands_on_off(#{ endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"] }),
        commands_level_ctrl(#{ endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"] }),
        commands_color_ctrl(#{ endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"] }),
        numeric(#{ name: "min_level", endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"], access: "ALL", cluster: "genLevelCtrl", attribute: "minLevel", value_min: 1, value_max: 255, description: "Minimum level when decreasing" }),
        numeric(#{ name: "max_level", endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"], access: "ALL", cluster: "genLevelCtrl", attribute: "maxLevel", value_min: 1, value_max: 255, description: "Maximum level when increasing" }),
        numeric(#{ name: "night_level", endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"], access: "ALL", cluster: "genLevelCtrl", attribute: "nightLevel", value_min: 1, value_max: 20, description: "Night level in %" }),
    ],
});
