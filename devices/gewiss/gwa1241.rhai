// Gewiss GWA1241 — ChorusSmart 2-channel push button controller
// Port of the zigbee-herdsman-converters definition (src/devices/gewiss.ts, "GWA1241").

device(#{
    zigbee_model: ["GWA1241_PUSH_BUTTON_2_CH"],
    model: "GWA1241",
    vendor: "Gewiss",
    description: "ChorusSmart 2-channel push button controller",
    endpoints: #{ top: 1, bottom: 10 },
    multi_endpoint: true,

    exposes: [
        e::action(["press_top", "press_bottom"]),
    ],

    from_zigbee: [#{ cluster: "genBinaryInput", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let v = msg.data.presentValue;
               if v != 1 && v != true { return (); }
               switch msg.endpoint { 1 => #{ action: "press_top" }, 10 => #{ action: "press_bottom" }, _ => () }
           } }],
});
