// Tuya M9Pro — Smart 4 gang switch, curtain, smart light or scene. 1x thermostat control
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "M9Pro").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_iwyqtclw" },
    ],
    model: "M9Pro",
    vendor: "Tuya",
    description: "Smart 4 gang switch, curtain, smart light or scene. 1x thermostat control",
    disable_default_response: true,
    multi_endpoint: true,

    exposes: [
        tuya::exposes::switch_().with_endpoint("l1"),
        tuya::exposes::switch_().with_endpoint("l2"),
        tuya::exposes::switch_().with_endpoint("l3"),
        tuya::exposes::switch_().with_endpoint("l4"),
        e::enum_("mode", access::STATE_SET, ["switch", "scene", "smart_light", "curtain"]).with_description("Switch 1 mode").with_endpoint("l1"),
        e::enum_("mode", access::STATE_SET, ["switch", "scene", "smart_light", "curtain"]).with_description("Switch 2 mode").with_endpoint("l2"),
        e::enum_("mode", access::STATE_SET, ["switch", "scene", "smart_light", "curtain"]).with_description("Switch 3 mode").with_endpoint("l3"),
        e::enum_("mode", access::STATE_SET, ["switch", "scene", "smart_light", "curtain", "thermostat"]).with_description("Switch 4 mode").with_endpoint("l4"),
        e::text("name", access::STATE_SET).with_description("Name for Switch 1 (max 8 chars displayed)").with_endpoint("l1"),
        e::text("name", access::STATE_SET).with_description("Name for Switch 2 (max 8 chars displayed)").with_endpoint("l2"),
        e::text("name", access::STATE_SET).with_description("Name for Switch 3 (max 8 chars displayed)").with_endpoint("l3"),
        e::text("name", access::STATE_SET).with_description("Name for Switch 4 (max 8 chars displayed)").with_endpoint("l4"),
        e::text("scene_name", access::STATE_SET).with_description("Scene name for switch 1 (max 8 chars displayed)").with_endpoint("l1"),
        e::text("scene_name", access::STATE_SET).with_description("Scene name for switch 2 (max 8 chars displayed)").with_endpoint("l2"),
        e::text("scene_name", access::STATE_SET).with_description("Scene name for switch 3 (max 8 chars displayed)").with_endpoint("l3"),
        e::text("scene_name", access::STATE_SET).with_description("Scene name for switch 4 (max 8 chars displayed)").with_endpoint("l4"),
        e::text("dimmer_name", access::STATE_SET).with_description("Smart Light name for switch 1 (max 8 chars displayed)").with_endpoint("l1"),
        e::text("dimmer_name", access::STATE_SET).with_description("Smart Light name for switch 2 (max 8 chars displayed)").with_endpoint("l2"),
        e::text("dimmer_name", access::STATE_SET).with_description("Smart Light name for switch 3 (max 8 chars displayed)").with_endpoint("l3"),
        e::text("dimmer_name", access::STATE_SET).with_description("Smart Light name for switch 4 (max 8 chars displayed)").with_endpoint("l4"),
        e::binary("dimmer_switch", access::STATE_SET, "ON", "OFF").with_description("Smart Light - toggle switch 1").with_endpoint("l1"),
        e::binary("dimmer_switch", access::STATE_SET, "ON", "OFF").with_description("Smart Light - toggle switch 2").with_endpoint("l2"),
        e::binary("dimmer_switch", access::STATE_SET, "ON", "OFF").with_description("Smart Light - toggle switch 3").with_endpoint("l3"),
        e::binary("dimmer_switch", access::STATE_SET, "ON", "OFF").with_description("Smart Light - toggle switch 4").with_endpoint("l4"),
        e::numeric("brightness", access::STATE_GET).with_description("Brightness for endpoint 1 (Read Only)").with_value_min(0).with_value_max(254).with_endpoint("l1"),
        e::numeric("brightness", access::STATE_GET).with_description("Brightness for endpoint 2 (Read Only)").with_value_min(0).with_value_max(254).with_endpoint("l2"),
        e::numeric("brightness", access::STATE_GET).with_description("Brightness for endpoint 3 (Read Only)").with_value_min(0).with_value_max(254).with_endpoint("l3"),
        e::numeric("brightness", access::STATE_GET).with_description("Brightness for endpoint 4 (Read Only)").with_value_min(0).with_value_max(254).with_endpoint("l4"),
        e::numeric("color_temp", access::STATE_GET).with_description("Color temp for endpoint 1 (Read Only)").with_value_min(0).with_value_max(254).with_endpoint("l1"),
        e::numeric("color_temp", access::STATE_GET).with_description("Color temp for endpoint 2 (Read Only)").with_value_min(0).with_value_max(254).with_endpoint("l2"),
        e::numeric("color_temp", access::STATE_GET).with_description("Color temp for endpoint 3 (Read Only)").with_value_min(0).with_value_max(254).with_endpoint("l3"),
        e::numeric("color_temp", access::STATE_GET).with_description("Color temp for endpoint 4 (Read Only)").with_value_min(0).with_value_max(254).with_endpoint("l4"),
        e::text("curtain_name", access::STATE_SET).with_description("Curtain name for switch 1 (max 8 chars displayed)").with_endpoint("l1"),
        e::text("curtain_name", access::STATE_SET).with_description("Curtain name for switch 2 (max 8 chars displayed)").with_endpoint("l2"),
        e::text("curtain_name", access::STATE_SET).with_description("Curtain name for switch 3 (max 8 chars displayed)").with_endpoint("l3"),
        e::text("curtain_name", access::STATE_SET).with_description("Curtain name for switch 4 (max 8 chars displayed)").with_endpoint("l4"),
        e::binary("curtain_switch", access::STATE_SET, "ON", "OFF").with_description("Curtain - toggle switch 1").with_endpoint("l1"),
        e::binary("curtain_switch", access::STATE_SET, "ON", "OFF").with_description("Curtain - toggle switch 2").with_endpoint("l2"),
        e::binary("curtain_switch", access::STATE_SET, "ON", "OFF").with_description("Curtain - toggle switch 3").with_endpoint("l3"),
        e::binary("curtain_switch", access::STATE_SET, "ON", "OFF").with_description("Curtain - toggle switch 4").with_endpoint("l4"),
        e::numeric("group_id", access::STATE_SET).with_description("Group ID to bind to for switch 1.").with_value_min(1).with_value_max(10000).with_endpoint("l1"),
        e::numeric("group_id", access::STATE_SET).with_description("Group ID to bind to for switch 2.").with_value_min(1).with_value_max(10000).with_endpoint("l2"),
        e::numeric("group_id", access::STATE_SET).with_description("Group ID to bind to for switch 3.").with_value_min(1).with_value_max(10000).with_endpoint("l3"),
        e::numeric("group_id", access::STATE_SET).with_description("Group ID to bind to for switch 4.").with_value_min(1).with_value_max(10000).with_endpoint("l4"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Whole panel override.").with_category("config"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l1"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l2"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l3"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l4"),
        e::binary("show_weather", access::STATE_SET, "ON", "OFF").with_description("Show time and weather (on) or just switch names (off)"),
        e::binary("backlight", access::STATE_SET, "ON", "OFF").with_description("Button LED backlights"),
        e::enum_("show_screen", access::STATE_SET, ["motion", "on_press", "on"]).with_description("Screen display mode"),
        e::binary("thermostat", access::STATE_SET, "ON", "OFF").with_description("Thermostat - toggle switch"),
        e::text("thermostat_name", access::STATE_SET).with_description("Name for Thermostat (max 8 chars displayed)"),
        e::numeric("current_heating_setpoint", access::STATE_GET).with_description("Thermostat temperature setting (Read Only)").with_value_min(16).with_value_max(32),
        e::numeric("fan_mode", access::STATE_GET).with_description("Thermostat fan setting (Read Only)").with_value_min(0).with_value_max(3),
        e::enum_("scene_switch", access::STATE_SET, ["switch_1", "switch_2", "switch_3", "switch_4", "switch_5", "switch_6", "switch_7", "switch_8", "switch_9"]).with_description("Scene Switch"),
        e::action(["scene_0", "scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6", "scene_7", "scene_8"]),
        e::numeric("temperature_1", access::STATE_SET).with_description("Temperature").with_value_min(-65).with_value_max(99).with_value_step(0.1),
        e::enum_("condition_1", access::STATE_SET, ["sunny", "heavy_rain", "cloudy", "sandstorm", "light_snow", "snow", "freezing_fog", "rainstorm", "shower", "dust", "spit", "sleet", "yin", "freezing_rain", "rain", "fog", "heavy_shower", "heavy_snow", "heavy_downpour", "blizzard", "hailstone", "snow_shower", "haze", "thunder_shower"]).with_description("Weather condition"),
    ],

    from_zigbee: [
        // the thermostat's controls on the panel: only the first datapoint is read
        #{ cluster: "manuSpecificTuya", types: ["commandDataRequest"],
           convert: |msg, meta| {
               if msg.data.dpValues.is_empty() { return (); }
               let data = msg.data.dpValues[0].data;
               switch msg.data.dpValues[0].dp {
                   1 => #{ thermostat: if data.byte(0) != 0 { "ON" } else { "OFF" } },
                   2 => #{ current_heating_setpoint: data.byte(3) },
                   5 => #{ fan_mode: data.byte(0) },
               }
           } },
        #{ cluster: "genLevelCtrl", types: ["commandMoveToLevel", "commandMoveToLevelWithOnOff"],
           convert: |msg, meta| switch_light_state(msg, meta, "brightness", msg.data.level) },
        #{ cluster: "lightingColorCtrl", types: ["commandMoveToColorTemp"],
           convert: |msg, meta| switch_light_state(msg, meta, "color_temp", msg.data.colortemp) },
    ],
    to_zigbee: [
        // The device uses custom group command known from miboxer switches to bind to a group. It takes
        // the groups of all switches at once.
        #{ key: ["group_id"], convert_set: |key, value, meta| {
            let zones = switch_groups(meta.state);
            zones[meta.endpoint_name.sub_string(1)] = value;
            let list = [];
            for n in zones.keys() { list.push(#{ zoneNum: parse_int(n), groupId: js_number(zones[n]) }); }
            #{ actions: [zcl::command("genGroups", "miboxerSetZones", #{ zones: list })], state: #{ group_id: value } }
        } },
    ],

    extend: [
        tuya::weather_forecast(#{ include_current_weather: true, number_of_forecast_days: 3, correct_for_negative_values: false }),
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "action", #{ static_value: "scene_1" }],
            [2, "action", #{ static_value: "scene_2" }],
            [3, "action", #{ static_value: "scene_3" }],
            [4, "action", #{ static_value: "scene_4" }],
            [17, "action", #{ static_value: "scene_0" }],
            [18, "mode_l1", #{ lookup: #{ "switch": tuya::enum_(0), "scene": tuya::enum_(1), "smart_light": tuya::enum_(2), "curtain": tuya::enum_(3) } }],
            [19, "mode_l2", #{ lookup: #{ "switch": tuya::enum_(0), "scene": tuya::enum_(1), "smart_light": tuya::enum_(2), "curtain": tuya::enum_(3) } }],
            [20, "mode_l3", #{ lookup: #{ "switch": tuya::enum_(0), "scene": tuya::enum_(1), "smart_light": tuya::enum_(2), "curtain": tuya::enum_(3) } }],
            [21, "mode_l4", #{ lookup: #{ "switch": tuya::enum_(0), "scene": tuya::enum_(1), "smart_light": tuya::enum_(2), "curtain": tuya::enum_(3), "thermostat": tuya::enum_(4) } }],
            [24, "state_l1", "onOff"],
            [25, "state_l2", "onOff"],
            [26, "state_l3", "onOff"],
            [27, "state_l4", "onOff"],
            [36, "show_weather", "onOff"],
            [37, "show_screen", #{ lookup: #{ "motion": tuya::enum_(0), "on_press": tuya::enum_(1), "on": tuya::enum_(2) } }],
            [38, "power_on_behavior", "powerOnBehaviorEnum"],
            [39, "power_on_behavior_l1", "powerOnBehaviorEnum"],
            [40, "power_on_behavior_l2", "powerOnBehaviorEnum"],
            [41, "power_on_behavior_l3", "powerOnBehaviorEnum"],
            [42, "power_on_behavior_l4", "powerOnBehaviorEnum"],
            [101, "backlight", "onOff"],
            [102, "scene_switch", #{ lookup: #{ "switch_1": tuya::enum_(0), "switch_2": tuya::enum_(1), "switch_3": tuya::enum_(2), "switch_4": tuya::enum_(3), "switch_5": tuya::enum_(4), "switch_6": tuya::enum_(5), "switch_7": tuya::enum_(6), "switch_8": tuya::enum_(7), "switch_9": tuya::enum_(8) } }],
            [103, "name_l1", #{ hex_utf8: 8 }],
            [104, "name_l2", #{ hex_utf8: 8 }],
            [105, "name_l3", #{ hex_utf8: 8 }],
            [106, "name_l4", #{ hex_utf8: 8 }],
            [107, "scene_name_l1", #{ hex_utf8: 8 }],
            [108, "scene_name_l2", #{ hex_utf8: 8 }],
            [109, "scene_name_l3", #{ hex_utf8: 8 }],
            [110, "scene_name_l4", #{ hex_utf8: 8 }],
            [111, "dimmer_name_l1", #{ hex_utf8: 8 }],
            [112, "dimmer_name_l2", #{ hex_utf8: 8 }],
            [113, "dimmer_name_l3", #{ hex_utf8: 8 }],
            [114, "dimmer_name_l4", #{ hex_utf8: 8 }],
            [115, "curtain_name_l1", #{ hex_utf8: 8 }],
            [116, "curtain_name_l2", #{ hex_utf8: 8 }],
            [117, "curtain_name_l3", #{ hex_utf8: 8 }],
            [118, "curtain_name_l4", #{ hex_utf8: 8 }],
            [119, "curtain_switch_l1", "onOff"],
            [120, "curtain_switch_l2", "onOff"],
            [121, "curtain_switch_l3", "onOff"],
            [122, "curtain_switch_l4", "onOff"],
            [123, "dimmer_switch_l1", "onOff"],
            [124, "dimmer_switch_l2", "onOff"],
            [125, "dimmer_switch_l3", "onOff"],
            [126, "dimmer_switch_l4", "onOff"],
            [127, "thermostat", "onOff"],
            [128, "thermostat_name", #{ hex_utf8: 8 }],
        ]),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 1], ["l3", 1], ["l4", 1]] }),
    ],
});

// The known `group_id_l<n>`, by switch number
fn switch_groups(state) {
    let groups = #{};
    for key in state.keys() {
        if key.starts_with("group_id_l") { groups[key.sub_string(10)] = state[key]; }
    }
    groups
}

// A command the panel sent to the group of one of its switches in smart light mode
fn switch_light_state(msg, meta, name, value) {
    let groups = switch_groups(meta.state);
    let result = ();
    for n in groups.keys() {
        if js_string(groups[n]) == js_string(msg.group_id) {
            result = #{};
            result[`${name}_l${n}`] = value;
        }
    }
    result
}
