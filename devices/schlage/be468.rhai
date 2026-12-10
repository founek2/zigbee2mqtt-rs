// Schlage BE468 — Connect smart deadbolt
// Port of the zigbee-herdsman-converters definition (src/devices/schlage.ts, "BE468").

device(#{
    zigbee_model: ["BE468"],
    model: "BE468",
    vendor: "Schlage",
    description: "Connect smart deadbolt",
    pin_code_count: 30,

    exposes: [
        e::lock(),
        e::battery(),
        e::pincode(),
        e::lock_action(),
        e::lock_action_source_name(),
        e::lock_action_user(),
    ],

    from_zigbee: [fz::lock(), fz::lock_operation_event(), fz::battery(), fz::lock_pin_code_response(), fz::lock_programming_event()],
    to_zigbee: [tz::lock(), tz::pincode_lock()],

    configure: [
        zcl::bind("closuresDoorLock"),
        zcl::bind("genPowerCfg"),
        zcl::report("closuresDoorLock", "lockState", 0, 3600, 0),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"]),
    ],
});
