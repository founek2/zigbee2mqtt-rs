// Slacky-DIY FreePad-08K-SlD — DIY 8 buttons keypad
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "FreePad-08K-SlD").

import "local";

device(#{
    zigbee_model: ["FreePad-08K-SlD"],
    model: "FreePad-08K-SlD",
    vendor: "Slacky-DIY",
    description: "DIY 8 buttons keypad",
    ota: true,

    extend: [
        custom_cluster("genOnOffSwitchCfg", 7, #{ "customSwitchType": #{ id: 61440, type: 48 }, "customDeviceModelNumber": #{ id: 61442, type: 48 } }),
        custom_cluster("genLevelCtrl", 8, #{ "minLevel": #{ id: 2, type: 32 }, "maxLevel": #{ id: 3, type: 32 } }),
        custom_cluster("genScenes", 5, #{ "customSceneId": #{ id: 61440, type: 32 }, "customGroupId": #{ id: 61441, type: 33 } }),
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4], ["5", 5], ["6", 6], ["7", 7], ["8", 8]] }),
        battery(#{ percentage_reporting_config: #{ min: 3600, max: 14400, change: 0 } }),
        commands_on_off(#{ endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"] }),
        local::local_action(#{ endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"], reporting: false }),
        commands_level_ctrl(#{ endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"] }),
        commands_color_ctrl(#{ endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"] }),
        enum_lookup(#{ name: "switch_actions", endpoint_name: "1", lookup: [["off", 0], ["on", 1], ["toggle", 2]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch" }),
        enum_lookup(#{ name: "switch_actions", endpoint_name: "2", lookup: [["off", 0], ["on", 1], ["toggle", 2]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch" }),
        enum_lookup(#{ name: "switch_actions", endpoint_name: "3", lookup: [["off", 0], ["on", 1], ["toggle", 2]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch" }),
        enum_lookup(#{ name: "switch_actions", endpoint_name: "4", lookup: [["off", 0], ["on", 1], ["toggle", 2]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch" }),
        enum_lookup(#{ name: "switch_actions", endpoint_name: "5", lookup: [["off", 0], ["on", 1], ["toggle", 2]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch" }),
        enum_lookup(#{ name: "switch_actions", endpoint_name: "6", lookup: [["off", 0], ["on", 1], ["toggle", 2]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch" }),
        enum_lookup(#{ name: "switch_actions", endpoint_name: "7", lookup: [["off", 0], ["on", 1], ["toggle", 2]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch" }),
        enum_lookup(#{ name: "switch_actions", endpoint_name: "8", lookup: [["off", 0], ["on", 1], ["toggle", 2]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch" }),
        enum_lookup(#{ name: "switch_type", endpoint_name: "1", lookup: [["toggle", 0], ["momentary", 1], ["multifunction", 2], ["brightness_level", 3], ["brightness_level_up", 4], ["brightness_level_down", 5], ["move_to_color_temperature", 6], ["move_to_color_temperature_up", 7], ["move_to_color_temperature_down", 8], ["scene", 9]], cluster: "genOnOffSwitchCfg", attribute: "customSwitchType", description: "Switch type" }),
        enum_lookup(#{ name: "switch_type", endpoint_name: "2", lookup: [["toggle", 0], ["momentary", 1], ["multifunction", 2], ["brightness_level", 3], ["brightness_level_up", 4], ["brightness_level_down", 5], ["move_to_color_temperature", 6], ["move_to_color_temperature_up", 7], ["move_to_color_temperature_down", 8], ["scene", 9]], cluster: "genOnOffSwitchCfg", attribute: "customSwitchType", description: "Switch type" }),
        enum_lookup(#{ name: "switch_type", endpoint_name: "3", lookup: [["toggle", 0], ["momentary", 1], ["multifunction", 2], ["brightness_level", 3], ["brightness_level_up", 4], ["brightness_level_down", 5], ["move_to_color_temperature", 6], ["move_to_color_temperature_up", 7], ["move_to_color_temperature_down", 8], ["scene", 9]], cluster: "genOnOffSwitchCfg", attribute: "customSwitchType", description: "Switch type" }),
        enum_lookup(#{ name: "switch_type", endpoint_name: "4", lookup: [["toggle", 0], ["momentary", 1], ["multifunction", 2], ["brightness_level", 3], ["brightness_level_up", 4], ["brightness_level_down", 5], ["move_to_color_temperature", 6], ["move_to_color_temperature_up", 7], ["move_to_color_temperature_down", 8], ["scene", 9]], cluster: "genOnOffSwitchCfg", attribute: "customSwitchType", description: "Switch type" }),
        enum_lookup(#{ name: "switch_type", endpoint_name: "5", lookup: [["toggle", 0], ["momentary", 1], ["multifunction", 2], ["brightness_level", 3], ["brightness_level_up", 4], ["brightness_level_down", 5], ["move_to_color_temperature", 6], ["move_to_color_temperature_up", 7], ["move_to_color_temperature_down", 8], ["scene", 9]], cluster: "genOnOffSwitchCfg", attribute: "customSwitchType", description: "Switch type" }),
        enum_lookup(#{ name: "switch_type", endpoint_name: "6", lookup: [["toggle", 0], ["momentary", 1], ["multifunction", 2], ["brightness_level", 3], ["brightness_level_up", 4], ["brightness_level_down", 5], ["move_to_color_temperature", 6], ["move_to_color_temperature_up", 7], ["move_to_color_temperature_down", 8], ["scene", 9]], cluster: "genOnOffSwitchCfg", attribute: "customSwitchType", description: "Switch type" }),
        enum_lookup(#{ name: "switch_type", endpoint_name: "7", lookup: [["toggle", 0], ["momentary", 1], ["multifunction", 2], ["brightness_level", 3], ["brightness_level_up", 4], ["brightness_level_down", 5], ["move_to_color_temperature", 6], ["move_to_color_temperature_up", 7], ["move_to_color_temperature_down", 8], ["scene", 9]], cluster: "genOnOffSwitchCfg", attribute: "customSwitchType", description: "Switch type" }),
        enum_lookup(#{ name: "switch_type", endpoint_name: "8", lookup: [["toggle", 0], ["momentary", 1], ["multifunction", 2], ["brightness_level", 3], ["brightness_level_up", 4], ["brightness_level_down", 5], ["move_to_color_temperature", 6], ["move_to_color_temperature_up", 7], ["move_to_color_temperature_down", 8], ["scene", 9]], cluster: "genOnOffSwitchCfg", attribute: "customSwitchType", description: "Switch type" }),
        commands_scenes(#{ endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"] }),
        numeric(#{ name: "scene_id", endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"], access: "ALL", cluster: "genScenes", attribute: "customSceneId", value_min: 0, value_max: 255, description: "Scene ID" }),
        numeric(#{ name: "group_id", endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"], access: "ALL", cluster: "genScenes", attribute: "customGroupId", value_min: 0, value_max: 65527, description: "Group ID for scenes" }),
        numeric(#{ name: "min_level", endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"], access: "ALL", cluster: "genLevelCtrl", attribute: "minLevel", value_min: 1, value_max: 255, description: "Minimum level when decreasing" }),
        numeric(#{ name: "max_level", endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"], access: "ALL", cluster: "genLevelCtrl", attribute: "maxLevel", value_min: 1, value_max: 255, description: "Maximum level when increasing" }),
    ],
});
