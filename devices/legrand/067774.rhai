// Legrand 067774 — Wireless double remote switch
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "067774").

device(#{
    zigbee_model: [" Double gangs remote switch\u0000\u0000\u0000\u0000"],
    model: "067774",
    vendor: "Legrand",
    description: "Wireless double remote switch",
    publish_duplicate_transaction: true,
    ota: true,
    endpoints: #{ left: 1, right: 2 },
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["identify", "on", "off", "toggle", "brightness_move_up", "brightness_move_down", "brightness_stop"]),
    ],

    from_zigbee: [fz::identify(), fz::command_on(), fz::command_off(), fz::command_toggle(), fz::command_move(), fz::command_stop(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    extend: [
        legrand::read_initial_battery_state(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 2 }),
    ],
});
