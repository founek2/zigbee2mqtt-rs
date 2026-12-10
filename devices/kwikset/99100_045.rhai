// Kwikset 99100-045 — 910 SmartCode traditional electronic deadbolt
// Port of the zigbee-herdsman-converters definition (src/devices/kwikset.ts, "99100-045").

device(#{
    zigbee_model: ["SMARTCODE_DEADBOLT_5"],
    model: "99100-045",
    vendor: "Kwikset",
    description: "910 SmartCode traditional electronic deadbolt",
    pin_code_count: 30,

    exposes: [
        e::lock(),
        e::battery(),
        e::pincode(),
        e::lock_action(),
        e::lock_action_source_name(),
        e::lock_action_user(),
    ],

    from_zigbee: [fz::lock(), fz::lock_operation_event(), fz::battery(), fz::lock_programming_event(), fz::lock_pin_code_response()],
    to_zigbee: [tz::lock(), tz::pincode_lock()],

    configure: [
        zcl::bind("closuresDoorLock", #{ endpoint: 2 }),
        zcl::bind("genPowerCfg", #{ endpoint: 2 }),
        zcl::report("closuresDoorLock", "lockState", 0, 3600, 0, #{ endpoint: 2 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 2 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 2 }),
    ],
});
