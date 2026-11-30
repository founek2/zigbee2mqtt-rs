// Airam CTR.UBX — CTR.U remote BX
// Port of the zigbee-herdsman-converters definition (src/devices/airam.ts, "CTR.UBX").

device(#{
    zigbee_model: ["ZBT-Remote-EU-DIMV2A2"],
    model: "CTR.UBX",
    vendor: "Airam",
    description: "CTR.U remote BX",

    exposes: [
        e::action(["on", "off", "brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down", "brightness_stop", "recall_*"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_step(), fz::command_move(), fz::command_stop(), fz::command_recall()],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genScenes", #{ endpoint: 1 }),
    ],
});
