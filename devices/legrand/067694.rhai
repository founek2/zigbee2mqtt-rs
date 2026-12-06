// Legrand 067694 — Remote toggle switch
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "067694").

device(#{
    zigbee_model: [" Remote toggle switch\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000"],
    model: "067694",
    vendor: "Legrand",
    description: "Remote toggle switch",
    white_label: [
        #{ vendor: "BTicino", model: "3577C", description: "Wireless control module for a traditional two-way switch or pushbutton" },
    ],
    ota: true,

    exposes: [
        e::battery(),
        e::action(["identify", "on", "off", "toggle"]),
    ],

    from_zigbee: [fz::identify(), fz::command_on(), fz::command_off(), fz::command_toggle(), fz::battery()],

    extend: [
        legrand::read_initial_battery_state(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
