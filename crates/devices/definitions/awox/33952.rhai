// AwoX 33952 — Remote controller
// Port of the zigbee-herdsman-converters definition (src/devices/awox.ts, "33952").

// `buffer[i]` of JavaScript: `()` past the end
fn at(b, i) { if i < b.len() { b[i] } else { () } }

// `action_group: msg.groupID` (0 for a command not sent to a group)
fn with_group(payload, msg) {
    if msg.group_id != () { payload.action_group = msg.group_id; }
    payload
}

device(#{
    zigbee_model: ["ERCU_Zm"],
    fingerprint: [
        #{ type: "EndDevice", manufacturer_name: "AwoX", model_id: "TLSR82xx", power_source: "Battery", endpoints: [#{ id: 1, profile_id: 260, device_id: 2048, input_clusters: [0, 3, 4, 4096], output_clusters: [0, 3, 4, 5, 6, 8, 768, 4096] }, #{ id: 3, profile_id: 4751, device_id: 2048, input_clusters: [65360, 65361], output_clusters: [65360, 65361] }] },
    ],
    model: "33952",
    vendor: "AwoX",
    description: "Remote controller",

    exposes: [
        e::action(["on", "off", "red", "refresh", "refresh_colored", "blue", "yellow", "green", "brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down", "brightness_stop", "recall_1", "color_temperature_step_up", "color_temperature_step_down", "color_blue", "color_green", "color_yellow", "color_red", "light_movement", "refresh", "recall_1", "recall_2"]),
    ],

    from_zigbee: [
        fz::command_on(),
        #{ cluster: "lightingColorCtrl", types: ["raw"],
           convert: |msg, meta| {
               let b = msg.data.raw;
               let common = at(b, 0) == 17 && at(b, 2) == 48 && at(b, 3) == 0 && at(b, 5) == 8 && at(b, 6) == 0;
               let color = if !common { () } else {
                   switch at(b, 4) { 255 | 254 => "red", 42 | 41 => "yellow", 85 | 84 => "green", 170 | 169 => "blue", _ => () }
               };
               if color != () { with_group(#{ action: color }, msg) }
           } },
        #{ cluster: "genLevelCtrl", types: ["raw"],
           convert: |msg, meta| {
               let b = msg.data.raw;
               let refresh = at(b, 0) == 17 && at(b, 2) == 16 && (at(b, 3) == 1 || at(b, 3) == 0) && at(b, 4) == 1;
               let long = at(b, 0) == 17 && at(b, 2) == 16 && at(b, 3) == 1 && at(b, 4) == 2;
               if refresh { return with_group(#{ action: "refresh" }, msg); }
               if long { return with_group(#{ action: "refresh_long" }, msg); }
           } },
        #{ cluster: "lightingColorCtrl", types: ["commandMoveHue"],
           convert: |msg, meta| {
               if msg.data.movemode == 1 && msg.data.rate == 12 { with_group(#{ action: "refresh_colored" }, msg) }
           } },
        fz::command_off(),
        fz::command_step(),
        fz::command_move(),
        fz::command_stop(),
        fz::command_recall(),
        fz::command_step_color_temperature(),
        #{ cluster: "lightingColorCtrl", types: ["raw", "commandEnhancedMoveHue", "commandStepColorTemp"],
           convert: |msg, meta| {
               let action = if msg.type == "raw" {
                   switch at(msg.data.raw, 4) { 0xd6 => "color_blue", 0xd4 => "color_green", 0xd2 => "color_yellow", 0xd0 => "color_red", _ => () }
               } else if msg.type == "commandEnhancedMoveHue" { "light_movement" } else { () };
               if action != () { #{ action: action } }
           } },
        #{ cluster: "genLevelCtrl", types: ["raw"],
           // the unique "Refresh" button (the standard commands are the fz converters above)
           convert: |msg, meta| if at(msg.data.raw, 1) == 0xdf { #{ action: "refresh" } } },
        #{ cluster: "genScenes", types: ["raw"],
           convert: |msg, meta| {
               let b = msg.data.raw;
               #{ action: `recall_${if b.len() > 0 { b[b.len() - 1].to_string() } else { "undefined" }}` }
           } },
    ],
});
