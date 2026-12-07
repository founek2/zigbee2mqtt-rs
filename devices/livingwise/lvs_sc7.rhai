// LivingWise LVS-SC7 — Scene controller 
// Port of the zigbee-herdsman-converters definition (src/devices/livingwise.ts, "LVS-SC7").

device(#{
    zigbee_model: ["75d430d66c164c26ac8601c05932dc94"],
    model: "LVS-SC7",
    vendor: "LivingWise",
    description: "Scene controller ",

    exposes: [
        e::action(["button_1_click", "button_1_hold", "button_1_release", "button_2_click", "button_2_hold", "button_2_release", "button_3_click", "button_3_hold", "button_3_release", "button_4_click", "button_4_hold", "button_4_release", "button_5_click", "button_5_hold", "button_5_release", "button_6_click", "button_6_hold", "button_6_release", "button_7_click", "button_7_hold", "button_7_release"]),
    ],

    from_zigbee: [#{ cluster: "23", types: ["raw"],
           // byte 3 the button (1..7), byte 5 the press (0 click, 2 hold, 3 release)
           convert: |msg, meta| {
               let raw = msg.data.raw;
               let button = raw.byte(3);
               if button < 1 || button > 7 { return (); }
               let action = if raw.len() <= 5 { "undefined" } else { switch raw[5] { 0 => "click", 2 => "hold", 3 => "release", _ => "undefined" } };
               #{ action: `button_${button}_${action}` }
           } }],
});
