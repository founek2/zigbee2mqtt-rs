// Linkind ZS232000178 — 1-key remote control
// Port of the zigbee-herdsman-converters definition (src/devices/linkind.ts, "ZS232000178").

device(#{
    zigbee_model: ["ZBT-DIMSwitch-D0001"],
    model: "ZS232000178",
    vendor: "Linkind",
    description: "1-key remote control",

    exposes: [
        e::action(["on", "off", "brightness_move_up", "brightness_move_down", "brightness_stop"]),
        e::battery(),
        e::battery_low(),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
