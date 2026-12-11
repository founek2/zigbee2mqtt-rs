// Heimgard Technologies HC-SLM-1 — Wattle door lock pro
// Port of the zigbee-herdsman-converters definition (src/devices/heimgard_technologies.ts, "HC-SLM-1").

device(#{
    zigbee_model: ["HC-SLM-1"],
    model: "HC-SLM-1",
    vendor: "Heimgard Technologies",
    description: "Wattle door lock pro",
    pin_code_count: 39,
    ota: true,

    exposes: [
        e::lock(),
        e::battery(),
        e::sound_volume(),
        e::numeric("auto_relock_time", access::ALL).with_unit("s").with_description("The number of seconds to wait after unlocking a lock before it automatically locks again. 0=disabled").with_value_min(0).with_value_max(3600),
        e::lock_action_user(),
        e::lock_action_source_name(),
        e::pincode(),
    ],

    from_zigbee: [fz::battery(), fz::lock_operation_event(), fz::lock_programming_event(), fz::lock(), fz::lock_pin_code_response(), fz::lock_user_status_response()],
    to_zigbee: [tz::identify(), tz::lock(), tz::lock_sound_volume(), tz::lock_auto_relock_time(), tz::pincode_lock(), tz::lock_userstatus()],

    configure: [
        zcl::bind("closuresDoorLock", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("closuresDoorLock", "lockState", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::read("closuresDoorLock", ["lockState", "soundVolume"], #{ endpoint: 1 }),
    ],
});
