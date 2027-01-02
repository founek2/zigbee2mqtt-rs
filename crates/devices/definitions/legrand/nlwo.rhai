// Legrand NLWO — Wireless triple remote switch
// Not in zigbee-herdsman-converters 26.139.0. From ZHA's quirk zhaquirks/legrand/wirelessswitch.py
// (zha-quirks 2.6.0): three buttons on endpoints 1 to 3, each sending on, off, move and stop, with
// Legrand's battery (as the double remote 067774, whose definition this follows).

device(#{
    // as the device reports it, and cut at its NUL padding and trimmed (herdsman's normalizeModelID)
    zigbee_model: [" NLWO - Triple remote switch", "NLWO - Triple remote switch"],
    model: "NLWO",
    vendor: "Legrand",
    description: "Wireless triple remote switch",
    publish_duplicate_transaction: true,
    ota: true,
    endpoints: #{ left: 1, center: 2, right: 3 },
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
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 3 }),
    ],
});
