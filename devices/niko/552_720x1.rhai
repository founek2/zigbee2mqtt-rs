// Niko 552-720X1 — Battery switch with 1 button
// Port of the zigbee-herdsman-converters definition (src/devices/niko.ts, "552-720X1").

device(#{
    zigbee_model: ["Battery switch, 1 button"],
    model: "552-720X1",
    vendor: "Niko",
    description: "Battery switch with 1 button",
    ota: true,

    exposes: [
        e::action(["on", "off", "brightness_move_up", "brightness_move_down", "brightness_stop"]),
        e::battery(),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::identify(), fz::battery(), fz::command_move(), fz::command_stop()],

    configure: [
        zcl::bind("genGroups", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
