// Shelly SBBT-102C — BLU Button Tough 1 ZB
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts). The press count is
// the endpoint (1-3); long presses arrive as scene recalls.

device(#{
    fingerprint: [#{ model_id: "BLU Button Tough 1 ZB", manufacturer_name: "Shelly" }],
    model: "SBBT-102C",
    vendor: "Shelly",
    description: "BLU Button Tough 1 ZB",
    version: "0.0.2",
    from_zigbee: [
        // fzLocal.one_button_events
        #{ cluster: "genOnOff", types: ["commandToggle"], convert: |msg, meta| {
            if already_processed(msg, meta) { return (); }
            switch msg.endpoint { 1 => #{ action: "single" }, 2 => #{ action: "double" }, 3 => #{ action: "triple" } }
        } },
        // fzLocal.one_button_scene_events
        #{ cluster: "genScenes", types: ["commandRecall"], convert: |msg, meta| {
            if already_processed(msg, meta) { return (); }
            switch msg.endpoint { 1 => #{ action: "single_long" }, 2 => #{ action: "double_long" }, 3 => #{ action: "triple_long" } }
        } },
    ],
    exposes: [e::action(["single", "double", "triple", "single_long", "double_long", "triple_long"])],
    extend: [battery(), identify()],
    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }), zcl::bind("genScenes", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }), zcl::bind("genScenes", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }), zcl::bind("genScenes", #{ endpoint: 3 }),
    ],
});
