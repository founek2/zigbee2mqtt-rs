// Sylvania 73743 — Lightify Smart Dimming Switch
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "73743").

device(#{
    zigbee_model: ["LIGHTIFY Dimming Switch"],
    model: "73743",
    vendor: "Sylvania",
    description: "Lightify Smart Dimming Switch",
    ota: true,

    exposes: [
        e::battery(),
        e::action(["up", "up_hold", "down", "down_hold", "up_release", "down_release"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
