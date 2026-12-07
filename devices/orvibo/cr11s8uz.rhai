// ORVIBO CR11S8UZ — Smart sticker switch
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "CR11S8UZ").

device(#{
    zigbee_model: ["3c4e4fc81ed442efaf69353effcdfc5f", "51725b7bcba945c8a595b325127461e9"],
    model: "CR11S8UZ",
    vendor: "ORVIBO",
    description: "Smart sticker switch",

    exposes: [
        e::action(["button_1_click", "button_1_hold", "button_1_release", "button_2_click", "button_2_hold", "button_2_release", "button_3_click", "button_3_hold", "button_3_release", "button_4_click", "button_4_hold", "button_4_release"]),
    ],

    from_zigbee: [#{ cluster: "23", types: ["raw"],
           // byte 3 the button (3, 11, 7, 15 for buttons 1..4), byte 5 the press
           convert: |msg, meta| {
               let raw = msg.data.raw;
               let button = switch raw.byte(3) { 3 => "button_1", 11 => "button_2", 7 => "button_3", 15 => "button_4" };
               if button == () || raw.len() <= 3 { return (); }
               let action = if raw.len() <= 5 { "undefined" } else { switch raw[5] { 0 => "click", 2 => "hold", 3 => "release", _ => "undefined" } };
               #{ action: `${button}_${action}` }
           } }],
});
