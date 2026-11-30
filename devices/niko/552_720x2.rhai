// Niko 552-720X2 — Battery switch with 2 buttons
// Port of the zigbee-herdsman-converters definition (src/devices/niko.ts, "552-720X2").

device(#{
    zigbee_model: ["Battery switch, 2 button"],
    model: "552-720X2",
    vendor: "Niko",
    description: "Battery switch with 2 buttons",
    ota: true,
    endpoints: #{ left: 1, right: 2 },
    multi_endpoint: true,

    exposes: [
        e::action(["on_left", "off_left", "on_right", "off_right", "brightness_move_up_left", "brightness_move_up_right", "brightness_move_down_left", "brightness_move_down_right", "brightness_stop_left", "brightness_stop_right"]),
        e::battery(),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::identify(), fz::battery(), fz::command_move(), fz::command_stop()],

    configure: [
        zcl::bind("genGroups", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 2 }),
    ],
});
