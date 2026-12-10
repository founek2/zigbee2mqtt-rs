// Danalock V3-BTZB/V3-BTZBE — BT/ZB smartlock
// Port of the zigbee-herdsman-converters definition (src/devices/danalock.ts, "V3-BTZB/V3-BTZBE").

device(#{
    zigbee_model: ["V3-BTZB", "V3-BTZBE"],
    model: "V3-BTZB/V3-BTZBE",
    vendor: "Danalock",
    description: "BT/ZB smartlock",
    pin_code_count: 20,
    ota: true,

    exposes: [
        e::lock(),
        e::battery(),
        e::pincode(),
        e::lock_action(),
        e::lock_action_source_name(),
        e::lock_action_user(),
    ],

    from_zigbee: [fz::lock(), fz::lock_operation_event(), fz::battery(), fz::lock_programming_event(), fz::lock_pin_code_response()],
    to_zigbee: [tz::lock(), tz::pincode_lock(), tz::lock_userstatus()],

    configure: [
        zcl::bind("closuresDoorLock", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("closuresDoorLock", "lockState", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
