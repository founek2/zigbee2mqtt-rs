// Kwikset 66492-001 — Home connect smart lock conversion kit
// Port of the zigbee-herdsman-converters definition (src/devices/kwikset.ts, "66492-001").

device(#{
    zigbee_model: ["SMARTCODE_CONVERT_GEN1", "Smartcode"],
    model: "66492-001",
    vendor: "Kwikset",
    description: "Home connect smart lock conversion kit",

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
        zcl::report("closuresDoorLock", "lockState", 0, 3600, 0, #{ endpoint: 2 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 2 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 2 }),
    ],
});
