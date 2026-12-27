// Kwikset 99100-006 — 910 SmartCode traditional electronic deadbolt
// Port of the zigbee-herdsman-converters definition (src/devices/kwikset.ts, "99100-006").

device(#{
    zigbee_model: ["SMARTCODE_DEADBOLT_5_L"],
    model: "99100-006",
    vendor: "Kwikset",
    description: "910 SmartCode traditional electronic deadbolt",

    exposes: [
        e::lock(),
        e::battery(),
        e::lock_action(),
        e::lock_action_source_name(),
        e::lock_action_user(),
    ],

    from_zigbee: [fz::lock(), fz::lock_operation_event(), fz::battery()],
    to_zigbee: [tz::lock()],

    configure: [
        zcl::bind("closuresDoorLock", #{ endpoint: 2 }),
        zcl::bind("genPowerCfg", #{ endpoint: 2 }),
        reporting::lock_state(#{ endpoint: 2 }),
        reporting::battery_percentage_remaining(#{ endpoint: 2 }),
    ],
});
