// Legrand 067646 — Wireless shutter switch
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "067646").

device(#{
    zigbee_model: [" Shutters central remote switch"],
    model: "067646",
    vendor: "Legrand",
    description: "Wireless shutter switch",
    publish_duplicate_transaction: true,
    ota: true,

    exposes: [
        e::battery(),
        e::action(["identify", "open", "close", "stop", "moving", "stopped"]),
    ],

    from_zigbee: [fz::identify(), fz::command_cover_open(), fz::command_cover_close(), fz::command_cover_stop(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }), legrand::fz_binary_input_moving(), legrand::stop_poll_on_checkin()],

    extend: [
        legrand::read_initial_battery_state(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genBinaryInput", #{ endpoint: 1 }),
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
    ],
});
