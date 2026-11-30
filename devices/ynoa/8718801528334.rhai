// Ynoa 8718801528334 — Remote control one button dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/ynoa.ts, "8718801528334").

device(#{
    zigbee_model: ["ZBT-DIMSwitch-D0000"],
    model: "8718801528334",
    vendor: "Ynoa",
    description: "Remote control one button dimmer",

    exposes: [
        e::action(["on", "off", "brightness_move_up", "brightness_move_down", "brightness_stop"]),
        e::battery(),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
