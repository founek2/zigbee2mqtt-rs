// Shelly SBBT-104CUS — BLU RC Button 4 ZB (white labels: SBBT-004CEU BLU Wall Switch 4 ZB,
// SBBT-104CEU BLU Wall Switch 4 ZB DK)
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).

// fzLocal.four_buttons_single_events: on / off on endpoints 1-2 (rocker mode) or toggle on 1-4
fn four_buttons_single(msg) {
    switch `${msg.endpoint}_${msg.type}` {
        "1_commandOn" => "1_single",
        "1_commandOff" => "2_single",
        "2_commandOn" => "3_single",
        "2_commandOff" => "4_single",
        "1_commandToggle" => "1_single",
        "2_commandToggle" => "2_single",
        "3_commandToggle" => "3_single",
        "4_commandToggle" => "4_single",
    }
}

// fzLocal.four_buttons_hold_events
fn four_buttons_hold(msg) {
    switch `${msg.endpoint}_${msg.data.stepmode}` {
        "1_0" => "1_hold",
        "1_1" => "2_hold",
        "2_0" => "3_hold",
        "2_1" => "4_hold",
    }
}

// fzLocal.four_buttons_scene_events: scene 1 / 2 = double / triple, 11-13 = long presses
fn four_buttons_scene(msg) {
    let button = msg.endpoint;
    if button < 1 || button > 4 {
        return ();
    }
    let press = switch msg.data.sceneid { 1 => "double", 2 => "triple", 11 => "single_long", 12 => "double_long", 13 => "triple_long" };
    if type_of(press) == "()" { () } else { `${button}_${press}` }
}

fn action(event) {
    if type_of(event) == "()" { () } else { #{ action: event } }
}

device(#{
    zigbee_model: ["BLU RC Button 4 ZB", "BLU Wall Switch 4 ZB", "BLU Wall Switch 4 ZB DK"],
    model: "SBBT-104CUS",
    vendor: "Shelly",
    description: "BLU RC Button 4 ZB",
    version: "0.0.2",
    white_label: [
        #{ vendor: "Shelly", model: "SBBT-004CEU", description: "BLU Wall Switch 4 ZB", fingerprint: [#{ model_id: "BLU Wall Switch 4 ZB" }] },
        #{ vendor: "Shelly", model: "SBBT-104CEU", description: "BLU Wall Switch 4 ZB DK", fingerprint: [#{ model_id: "BLU Wall Switch 4 ZB DK" }] },
    ],
    from_zigbee: [
        #{ cluster: "genOnOff", types: ["commandOn", "commandOff", "commandToggle"], convert: |msg, meta|
            if already_processed(msg, meta) { () } else { action(four_buttons_single(msg)) } },
        #{ cluster: "genLevelCtrl", types: ["commandStep"], convert: |msg, meta|
            if already_processed(msg, meta) { () } else { action(four_buttons_hold(msg)) } },
        #{ cluster: "genScenes", types: ["commandRecall"], convert: |msg, meta|
            if already_processed(msg, meta) { () } else { action(four_buttons_scene(msg)) } },
    ],
    exposes: [e::action([
        "1_single", "2_single", "3_single", "4_single",
        "1_double", "2_double", "3_double", "4_double",
        "1_triple", "2_triple", "3_triple", "4_triple",
        "1_single_long", "2_single_long", "3_single_long", "4_single_long",
        "1_double_long", "2_double_long", "3_double_long", "4_double_long",
        "1_triple_long", "2_triple_long", "3_triple_long", "4_triple_long",
        "1_hold", "2_hold", "3_hold", "4_hold",
    ])],
    extend: [battery(), identify()],
    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }), zcl::bind("genLevelCtrl", #{ endpoint: 1 }), zcl::bind("genScenes", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }), zcl::bind("genLevelCtrl", #{ endpoint: 2 }), zcl::bind("genScenes", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }), zcl::bind("genLevelCtrl", #{ endpoint: 3 }), zcl::bind("genScenes", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }), zcl::bind("genLevelCtrl", #{ endpoint: 4 }), zcl::bind("genScenes", #{ endpoint: 4 }),
    ],
});
