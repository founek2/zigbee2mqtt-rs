// Legrand 064873 — Home & away switch / master switch
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "064873").

device(#{
    zigbee_model: [" Master remote SW Home / Away\u0000\u0000"],
    model: "064873",
    vendor: "Legrand",
    description: "Home & away switch / master switch",
    white_label: [
        #{ vendor: "BTicino", model: "LN4570CWI" },
    ],
    ota: true,

    exposes: [
        e::battery(),
        e::action(["enter", "leave", "sleep", "wakeup", "center"]),
    ],

    from_zigbee: [legrand::fz_scenes(), legrand::fz_master_switch_center(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }), legrand::stop_poll_on_checkin()],

    extend: [
        legrand::read_initial_battery_state(),
        legrand::devices_cluster(),
    ],

    configure: [
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
    ],
});
