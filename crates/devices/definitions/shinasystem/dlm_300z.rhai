// ShinaSystem DLM-300Z — Sihas door lock
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "DLM-300Z").

device(#{
    zigbee_model: ["DLM-300Z"],
    model: "DLM-300Z",
    vendor: "ShinaSystem",
    description: "Sihas door lock",
    pin_code_count: 4,
    ota: true,

    exposes: [
        e::battery(),
        e::lock(),
        e::enum_("door_state", access::STATE, ["open", "closed"]).with_description("Door status"),
        e::lock_action(),
        e::lock_action_source_name(),
        e::lock_action_user(),
        e::composite("pin_code", "pin_code", access::ALL).with_feature(e::numeric("user", access::SET).with_description("User ID can only number 1")).with_feature(e::numeric("pin_code", access::SET).with_description("Pincode to set, set pincode(4 digit) to null to clear")),
    ],

    from_zigbee: [fz::lock(), fz::battery(), fz::lock_operation_event(), fz::lock_programming_event(), fz::lock_pin_code_response()],
    to_zigbee: [tz::lock(), tz::pincode_lock()],

    configure: [
        zcl::bind("closuresDoorLock", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::lock_state(#{ endpoint: 1, min: 0, max: 3600, change: 0 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1, min: 600, max: 21600, change: 1 }),
        reporting::door_state(#{ endpoint: 1 }),
    ],
});
