// Svetomaniya QS-Zigbee-SEC01-Mod — Smart light switch module 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "QS-Zigbee-SEC01-Mod").

import "local";

device(#{
    zigbee_model: ["QS-Zigbee-SEC01-Mod"],
    model: "QS-Zigbee-SEC01-Mod",
    vendor: "Svetomaniya",
    description: "Smart light switch module 1 gang",
    ota: true,

    extend: [
        custom_cluster("genOnOffSwitchCfg", 7, #{ "customSwitchType": #{ id: 61440, type: 48 }, "customRelayControl": #{ id: 61441, type: 48 } }),
        custom_cluster("genLevelCtrl", 8, #{ "minLevel": #{ id: 2, type: 32 }, "maxLevel": #{ id: 3, type: 32 } }),
        custom_cluster("genScenes", 5, #{ "customSceneId": #{ id: 61440, type: 32 }, "customGroupId": #{ id: 61441, type: 33 } }),
        on_off(#{ power_on_behavior: true }),
        commands_on_off(),
        local::local_action(#{ reporting: false }),
        commands_level_ctrl(),
        commands_color_ctrl(),
        enum_lookup(#{ name: "switch_actions", lookup: [["off", 0], ["on", 1]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch" }),
        enum_lookup(#{ name: "switch_type", lookup: [["toggle", 0], ["momentary", 1], ["multifunction", 2], ["light_cct_control", 3], ["light_rgb_control", 6], ["scene", 9]], cluster: "genOnOffSwitchCfg", attribute: "customSwitchType", description: "Switch type" }),
        enum_lookup(#{ name: "operation_mode", lookup: [["control_relay", 0], ["decoupled", 1]], cluster: "genOnOffSwitchCfg", attribute: "customRelayControl", reporting: #{ min: 0, max: 65000, change: 0 }, description: "Relay decoupled" }),
        commands_scenes(),
        numeric(#{ name: "scene_id", access: "ALL", cluster: "genScenes", attribute: "customSceneId", value_min: 0, value_max: 255, description: "Scene ID" }),
        numeric(#{ name: "group_id", access: "ALL", cluster: "genScenes", attribute: "customGroupId", value_min: 0, value_max: 65527, description: "Group ID for scenes" }),
        numeric(#{ name: "min_level", access: "ALL", cluster: "genLevelCtrl", attribute: "minLevel", value_min: 1, value_max: 255, description: "Minimum level when decreasing" }),
        numeric(#{ name: "max_level", access: "ALL", cluster: "genLevelCtrl", attribute: "maxLevel", value_min: 1, value_max: 255, description: "Maximum level when increasing" }),
    ],
});
