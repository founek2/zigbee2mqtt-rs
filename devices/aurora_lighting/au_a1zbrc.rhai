// Aurora Lighting AU-A1ZBRC — AOne smart remote
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1ZBRC").

device(#{
    zigbee_model: ["Remote50AU"],
    model: "AU-A1ZBRC",
    vendor: "Aurora Lighting",
    description: "AOne smart remote",

    exposes: [
        e::battery(),
        e::action(["on", "off", "brightness_step_up", "brightness_step_down", "recall_1", "store_1"]),
    ],

    from_zigbee: [fz::battery(), fz::command_on(), fz::command_off(), fz::command_step(), fz::command_recall(), fz::command_store()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genScenes", #{ endpoint: 1 }),
    ],
});
