// Namron 4512797 — Simplify wireless rotary dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512797").
// The custom cluster's command buttonEvent is decoded by the script from the raw frame.

device(#{
    zigbee_model: ["4512797", "4512797_98", "4512798"],
    model: "4512797",
    vendor: "Namron",
    description: "Simplify wireless rotary dimmer",
    white_label: [
        #{ vendor: "Namron", model: "4512798", description: "Simplify wireless rotary dimmer", fingerprint: [#{ model_id: "4512798" }] },
    ],
    ota: true,

    exposes: [
        e::action(["hold", "double"]),
    ],

    from_zigbee: [#{ cluster: "namronPrivateE004", types: ["raw"],
           // commandButtonEvent (ID 0, sent by the device: button, code), decoded from the frame:
           // the custom cluster's commands aren't known to the decoder
           convert: |msg, meta| {
               let raw = msg.data.raw;
               let at = if (raw.byte(0) & 0x04) != 0 { 5 } else { 3 };
               if (raw.byte(0) & 0x0b) != 0x09 || raw.byte(at - 1) != 0 || raw.len() < at + 2 { return (); }
               let action = switch raw[at + 1] { 4 => "hold", 8 => "double" };
               if action == () { () } else { #{ action: action } }
           } }],

    extend: [
        custom_cluster("namronPrivateE004", 57348, #{ "levelUpStepSize": #{ id: 2, type: 32 }, "levelDownStepSize": #{ id: 3, type: 32 }, "colorTempUpStepSize": #{ id: 4, type: 32 }, "colorTempDownStepSize": #{ id: 5, type: 32 }, "levelColorMode": #{ id: 6, type: 48 } }),
        battery(#{ voltage: true }),
        commands_on_off(),
        commands_level_ctrl(),
        commands_color_ctrl(#{ commands: ["color_temperature_step_up", "color_temperature_step_down", "color_temperature_move_up", "color_temperature_move_down", "color_temperature_move_stop", "color_temperature_move"] }),
        numeric(#{ name: "level_up_step_size", cluster: "namronPrivateE004", attribute: "levelUpStepSize", description: "Brightness step when turning up", unit: "%", value_min: 1, value_max: 100, entity_category: "config" }),
        numeric(#{ name: "level_down_step_size", cluster: "namronPrivateE004", attribute: "levelDownStepSize", description: "Brightness step when turning down", unit: "%", value_min: 1, value_max: 100, entity_category: "config" }),
        numeric(#{ name: "color_temp_up_step_size", cluster: "namronPrivateE004", attribute: "colorTempUpStepSize", description: "Color temperature step when turning up", unit: "mired", value_min: 1, value_max: 254, entity_category: "config" }),
        numeric(#{ name: "color_temp_down_step_size", cluster: "namronPrivateE004", attribute: "colorTempDownStepSize", description: "Color temperature step when turning down", unit: "mired", value_min: 1, value_max: 254, entity_category: "config" }),
        enum_lookup(#{ name: "level_color_mode", cluster: "namronPrivateE004", attribute: "levelColorMode", lookup: [["brightness_only", 0], ["auto_switch", 1]], description: "Automatically return to brightness control after 10 seconds", entity_category: "config" }),
    ],
});
