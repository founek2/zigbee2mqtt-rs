// Schneider Electric 550D6001 — LK FUGA wiser wireless battery 4 button switch
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "550D6001").

device(#{
    zigbee_model: ["FLS/AIRLINK/4"],
    model: "550D6001",
    vendor: "Schneider Electric",
    description: "LK FUGA wiser wireless battery 4 button switch",
    white_label: [
        #{ vendor: "ELKO", model: "EKO07117" },
    ],
    ota: true,
    endpoints: #{ top: 21, bottom: 22 },
    multi_endpoint: true,

    exposes: [
        e::action(["on_top", "off_top", "on_bottom", "off_bottom", "brightness_move_up_top", "brightness_stop_top", "brightness_move_down_top", "brightness_stop_top", "brightness_move_up_bottom", "brightness_stop_bottom", "brightness_move_down_bottom", "brightness_stop_bottom"]),
        e::battery(),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 21 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 21 }),
        zcl::bind("genPowerCfg", #{ endpoint: 21 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 21 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 21 }),
        zcl::bind("genOnOff", #{ endpoint: 22 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 22 }),
    ],
});
