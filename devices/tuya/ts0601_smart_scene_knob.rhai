// Tuya TS0601_smart_scene_knob — Smart scene knob controller with 4 buttons
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_smart_scene_knob").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_nj7sfid2" },
    ],
    model: "TS0601_smart_scene_knob",
    vendor: "Tuya",
    description: "Smart scene knob controller with 4 buttons",

    exposes: [
        e::enum_("action", access::STATE, ["scene_1", "scene_2", "scene_3", "scene_4", "light_1_on", "light_1_off", "light_1_brightness_up", "light_1_brightness_down", "light_1_colortemp_up", "light_1_colortemp_down", "light_2_on", "light_2_off", "light_2_brightness_up", "light_2_brightness_down", "light_2_colortemp_up", "light_2_colortemp_down", "light_3_on", "light_3_off", "light_3_brightness_up", "light_3_brightness_down", "light_3_colortemp_up", "light_3_colortemp_down", "light_4_on", "light_4_off", "light_4_brightness_up", "light_4_brightness_down", "light_4_colortemp_up", "light_4_colortemp_down", "curtain_1_start", "curtain_1_stop", "curtain_1_position_open", "curtain_1_position_close", "curtain_2_start", "curtain_2_stop", "curtain_2_position_open", "curtain_2_position_close", "curtain_3_start", "curtain_3_stop", "curtain_3_position_open", "curtain_3_position_close", "curtain_4_start", "curtain_4_stop", "curtain_4_position_open", "curtain_4_position_close"]).with_description("Triggered action from scene button, light knob, or curtain control").with_category("diagnostic"),
        e::numeric("brightness", access::STATE).with_description("Brightness level from light mode (1-255)").with_value_min(1).with_value_max(255),
        e::numeric("color_temp", access::STATE).with_description("Color temperature from light mode (mired)").with_value_min(153).with_value_max(523),
        e::numeric("curtain_position", access::STATE).with_unit("%").with_description("Curtain position from curtain mode (0-100%)").with_value_min(0).with_value_max(100),
        e::enum_("assignment_status", access::STATE, ["unassigned", "waiting_button_1", "ready"]).with_description("Button assignment status").with_category("diagnostic"),
        e::numeric("base_group_id", access::STATE).with_description("Base Group ID for button 1 (buttons 2-4 are +20, +40, +60)").with_category("diagnostic"),
        e::numeric("action_button", access::STATE).with_description("Button number from last action").with_category("diagnostic").with_value_min(1).with_value_max(4),
        e::numeric("action_group", access::STATE).with_description("Group ID from last action").with_category("diagnostic"),
        e::enum_("bind_all_scene", access::SET, ["bind"]).with_description("Bind all buttons to Scene mode (red LED)").with_category("config"),
        e::enum_("bind_all_light", access::SET, ["bind"]).with_description("Bind all buttons to Light mode (green LED)").with_category("config"),
        e::enum_("bind_all_curtain", access::SET, ["bind"]).with_description("Bind all buttons to Curtain mode (blue LED)").with_category("config"),
        e::enum_("assign_button_1", access::SET, ["assign"]).with_description("Start assignment: press button 1 after clicking").with_category("config"),
        e::numeric("set_base_group_id", access::SET).with_description("Manually set base Group ID (advanced)").with_category("config").with_value_min(1).with_value_max(65000),
    ],

    from_zigbee: [local::fz_knob_light_on_off(), local::fz_knob_light_brightness(), local::fz_knob_light_color_temp(), local::fz_knob_curtain()],
    to_zigbee: [local::tz_knob_bind_all(), local::tz_knob_assign_button_1(), local::tz_knob_set_base_group_id()],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "action", #{ static_value: "scene_1" }],
            [2, "action", #{ static_value: "scene_2" }],
            [3, "action", #{ static_value: "scene_3" }],
            [4, "action", #{ static_value: "scene_4" }],
            [52, "binding_confirmation", "raw"],
            [102, "binding_config", "raw"],
        ]),
    ],
});
