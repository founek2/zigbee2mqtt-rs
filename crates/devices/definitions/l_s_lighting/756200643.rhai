// L&S Lighting 756200643 — Zigbee remote
// Port of the zigbee-herdsman-converters definition (src/devices/ls.ts, "756200643").
// A double press of on / off arrives as `commandOnWithRecallGlobalScene` /
// `commandOffWithEffect` (`lsModernExtend.commandsOnOffDouble`).

fn command_double(type_, action) {
    #{ cluster: "genOnOff", types: [type_],
       convert: |msg, meta| {
           if already_processed(msg, meta) { return (); }
           let payload = #{ action: postfix_with_endpoint_name(action, msg, meta) };
           add_action_group(payload, msg);
           payload
       } }
}

device(#{
    zigbee_model: ["SEMOTE"],
    model: "756200643",
    vendor: "L&S Lighting",
    description: "Zigbee remote",

    extend: [
        // `lsModernExtend.groupIdExpose`
        extend(#{ exposes: [e::numeric("action_group", access::STATE).with_description("Group where the action was triggered on")] }),
        // `lsModernExtend.commandsOnOffDouble`
        extend(#{
            exposes: [e::enum_("action", access::STATE, ["on_double", "off_double"]).with_description("Triggered action (e.g. a button click)").with_category("diagnostic")],
            from_zigbee: [command_double("commandOnWithRecallGlobalScene", "on_double"), command_double("commandOffWithEffect", "off_double")],
            configure: [zcl::setup_binding("genOnOff", #{ cluster_type: "output" })],
        }),
        commands_on_off(#{ commands: ["on", "off"] }),
        commands_level_ctrl(#{ commands: ["brightness_step_up", "brightness_step_down", "brightness_stop"] }),
        commands_color_ctrl(#{ commands: ["color_temperature_step_up", "color_temperature_step_down", "stop_move_step"] }),
    ],
});
