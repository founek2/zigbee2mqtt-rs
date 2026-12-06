// Legrand WNRCB46WH — Wired 4 scenes control
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "WNRCB46WH").

device(#{
    zigbee_model: [" Wired Scenes Command\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000"],
    model: "WNRCB46WH",
    vendor: "Legrand",
    description: "Wired 4 scenes control",
    publish_duplicate_transaction: true,

    exposes: [
        e::action(["identify", "button_1", "button_2", "button_3", "button_4"]),
    ],

    from_zigbee: [fz::identify(), #{ cluster: "genScenes", types: ["commandRecall"], convert: |msg, meta| { let g = msg.data.groupid; let names = #{ "65517": "button_1", "65516": "button_2", "65515": "button_3", "65514": "button_4" }; let name = names.get(`${g}`); #{ action: if name == () { `recall_group_${g}` } else { name }, action_group: g } } }],

    configure: [
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genScenes", #{ endpoint: 1 }),
    ],
});
