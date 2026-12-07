// Innr RC 110 — Innr RC 110 Remote Control
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RC 110").

device(#{
    zigbee_model: ["RC 110"],
    model: "RC 110",
    vendor: "Innr",
    description: "Innr RC 110 Remote Control",
    ota: true,
    endpoints: #{ all: 1, l1: 3, l2: 4, l3: 5, l4: 6, l5: 7, l6: 8 },
    multi_endpoint: true,

    exposes: [
        e::action(["on_*", "off_*", "brightness_*", "scene_*"]),
    ],

    from_zigbee: [fz::command_step(), fz::command_move(), fz::command_stop(), fz::command_on(), fz::command_off(), #{ cluster: "genLevelCtrl", types: ["commandMoveToLevel", "commandMoveToLevelWithOnOff"],
           convert: |msg, meta| {
               let scene = switch msg.data.level { 2 => "1", 52 => "2", 102 => "3", 153 => "4", 194 => "5", 254 => "6", _ => "undefined" };
               #{ action: `scene_${scene}` }
           } }],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genGroups", #{ endpoint: 1 }),
        zcl::bind("genScenes", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 4 }),
        zcl::bind("genOnOff", #{ endpoint: 5 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 5 }),
        zcl::bind("genOnOff", #{ endpoint: 6 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 6 }),
        zcl::bind("genOnOff", #{ endpoint: 7 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 7 }),
        zcl::bind("genOnOff", #{ endpoint: 8 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 8 }),
    ],
});
