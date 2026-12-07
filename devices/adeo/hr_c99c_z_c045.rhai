// ADEO HR-C99C-Z-C045 — RGB CTT LEXMAN ENKI remote control
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "HR-C99C-Z-C045").

device(#{
    zigbee_model: ["LXEK-5", "ZBEK-26"],
    model: "HR-C99C-Z-C045",
    vendor: "ADEO",
    description: "RGB CTT LEXMAN ENKI remote control",

    exposes: [
        e::battery(),
        e::action(["on", "off", "scene_1", "scene_2", "scene_3", "scene_4", "color_saturation_step_up", "color_saturation_step_down", "color_stop", "color_hue_step_up", "color_hue_step_down", "color_temperature_step_up", "color_temperature_step_down", "brightness_step_up", "brightness_step_down", "brightness_stop"]),
    ],

    from_zigbee: [fz::battery(), fz::command_on(), fz::command_off(), fz::command_step(), fz::command_stop(), fz::command_step_color_temperature(), fz::command_step_hue(), fz::command_step_saturation(), #{ cluster: "lightingColorCtrl", types: ["raw"],
           convert: |msg, meta| {
               let payload = #{ action: postfix_with_endpoint_name("color_stop", msg, meta) };
               add_action_group(payload, msg);
               payload
           } }, #{ cluster: "65024", types: ["raw"],
           // the scene is the next to last byte minus 9 (NaN for a shorter frame)
           convert: |msg, meta| {
               let raw = msg.data.raw;
               #{ action: if raw.len() < 2 { "scene_NaN" } else { `scene_${raw[raw.len() - 2] - 9}` } }
           } }],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("lightingColorCtrl", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
