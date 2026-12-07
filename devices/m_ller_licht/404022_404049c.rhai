// Müller Licht 404022/404049C — Tint dim remote control
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404022/404049C").

device(#{
    zigbee_model: ["tint-Remote-white"],
    fingerprint: [
        #{ model_id: "Remote Control", manufacturer_name: "MLI" },
    ],
    model: "404022/404049C",
    vendor: "Müller Licht",
    description: "Tint dim remote control",
    white_label: [
        #{ vendor: "Müller Licht", model: "404049D", description: "Tint dim remote control", fingerprint: [#{ model_id: "Remote Control", manufacturer_name: "MLI" }] },
    ],

    exposes: [
        e::action(["on", "off", "brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down", "brightness_stop", "color_temperature_move", "color_move", "scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6", "scene_7", "scene_8", "scene_9", "scene_10"]),
        e::numeric("action_group", access::STATE).with_description("Group where the action was triggered on"),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_step(), fz::command_move(), fz::command_stop(), fz::command_move_to_color_temp(), fz::command_move_to_color(), #{ cluster: "genBasic", types: ["write"],
           convert: |msg, meta| {
               // `scene_${msg.data["16389"]}` with herdsman's action group
               let scene = msg.data["16389"];
               let payload = #{ action: if scene == () { "scene_undefined" } else { `scene_${scene}` } };
               add_action_group(payload, msg);
               payload
           } }],

    extend: [
        force_power_source("Battery"),
    ],
});
