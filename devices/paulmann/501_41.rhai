// Paulmann 501.41 — Remote control Smart Home Zigbee 3.0 White
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "501.41").

device(#{
    zigbee_model: ["50141"],
    model: "501.41",
    vendor: "Paulmann",
    description: "Remote control Smart Home Zigbee 3.0 White",

    from_zigbee: [#{ cluster: "lightingColorCtrl", types: ["raw"],
           convert: |msg, meta| {
               let raw = msg.data.raw;
               if raw.len() == 5 && raw[2] == 0x47 { #{ action: "color_temperature_move_stop" } } else { () }
           } }],

    extend: [
        battery(#{ percentage_reporting: false }),
        commands_on_off(#{ commands: ["on", "off"] }),
        commands_level_ctrl(#{ commands: ["brightness_move_up", "brightness_move_down", "brightness_stop", "brightness_step_up", "brightness_step_down"] }),
        commands_color_ctrl(#{ commands: ["color_temperature_move_up", "color_temperature_move_down", "color_temperature_move_stop", "color_temperature_step_up", "color_temperature_step_down"] }),
        commands_scenes(#{ commands: ["store", "recall"] }),
    ],
});
