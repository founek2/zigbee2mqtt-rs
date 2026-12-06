// Legrand 067755 — Wireless 4 scenes control
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "067755").

device(#{
    zigbee_model: [" Pocket remote\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000", " Wireless Scenes Command\u0000\u0000\u0000\u0000\u0000\u0000\u0000"],
    model: "067755",
    vendor: "Legrand",
    description: "Wireless 4 scenes control",
    publish_duplicate_transaction: true,
    ota: true,

    exposes: [
        e::battery(),
        e::action(["identify", "button_1", "button_2", "button_3", "button_4"]),
    ],

    from_zigbee: [fz::identify(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }), #{ cluster: "genScenes", types: ["commandRecall"], convert: |msg, meta| { let g = msg.data.groupid; let names = #{ "65517": "button_1", "65516": "button_2", "65515": "button_3", "65514": "button_4" }; let name = names.get(`${g}`); #{ action: if name == () { `recall_group_${g}` } else { name }, action_group: g } } }],

    extend: [
        legrand::read_initial_battery_state(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genPollCtrl", #{ endpoint: 1 }),
    ],
});
