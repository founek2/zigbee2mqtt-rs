// Paulmann 500.67 — RGB remote control
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "500.67").

device(#{
    zigbee_model: ["RemoteControl", "50067"],
    model: "500.67",
    vendor: "Paulmann",
    description: "RGB remote control",

    exposes: [
        e::action(["on", "off", "toggle", "brightness_step_up", "brightness_step_down", "color_temperature_move", "color_move", "brightness_stop", "brightness_move_down", "brightness_move_up", "color_loop_set", "enhanced_move_to_hue_and_saturation", "scene_*"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_toggle(), fz::command_step(), fz::command_move_to_color_temp(), fz::command_move_to_color(), fz::command_stop(), fz::command_move(), fz::command_color_loop_set(), fz::command_enhanced_move_to_hue_and_saturation(), #{ cluster: "genBasic", types: ["write"],
           convert: |msg, meta| {
               // `scene_${msg.data["16389"]}` with herdsman's action group
               let scene = msg.data["16389"];
               let payload = #{ action: if scene == () { "scene_undefined" } else { `scene_${scene}` } };
               add_action_group(payload, msg);
               payload
           } }],
});
