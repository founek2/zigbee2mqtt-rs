// SMaBiT (Bitron Video) AV2010/23 — 4 button Zigbee remote control
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/23").

device(#{
    zigbee_model: ["AV2010/23", "902010/23"],
    model: "AV2010/23",
    vendor: "SMaBiT (Bitron Video)",
    description: "4 button Zigbee remote control",

    exposes: [
        e::action(["on", "off", "brightness_step_up", "brightness_step_down", "recall_*"]),
        e::battery_low(),
    ],

    from_zigbee: [fz::ias_no_alarm(), fz::command_on(), fz::command_off(), fz::command_step(), fz::command_recall()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
    ],
});
