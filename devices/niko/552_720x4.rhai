// Niko 552-720X4 — Battery switch with 4 buttons
// Port of the zigbee-herdsman-converters definition (src/devices/niko.ts, "552-720X4").

device(#{
    zigbee_model: ["Battery switch, 4 button"],
    model: "552-720X4",
    vendor: "Niko",
    description: "Battery switch with 4 buttons",
    ota: true,
    endpoints: #{ top_left: 1, bottom_left: 2, top_right: 3, bottom_right: 4 },
    multi_endpoint: true,

    exposes: [
        e::action(["on_top_left", "off_top_left", "on_bottom_left", "off_bottom_left", "on_top_right", "off_top_right", "on_bottom_right", "off_bottom_right", "brightness_move_up_top_left", "brightness_move_up_bottom_left", "brightness_move_up_top_right", "brightness_move_up_bottom_right", "brightness_move_down_top_left", "brightness_move_down_bottom_left", "brightness_move_down_top_right", "brightness_move_down_bottom_right", "brightness_stop_top_left", "brightness_stop_bottom_left", "brightness_stop_top_right", "brightness_stop_bottom_right"]),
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
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 4 }),
    ],
});
