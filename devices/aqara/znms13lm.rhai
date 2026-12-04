// Aqara ZNMS13LM — Smart door lock S2 Pro
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.lock.acn03").

device(#{
    zigbee_model: ["lumi.lock.acn03"],
    model: "ZNMS13LM",
    vendor: "Aqara",
    description: "Smart door lock S2 Pro",
    device_type: "EndDevice",

    from_zigbee: [lumi::fz_door_lock_report()],
    to_zigbee: [],
    exposes: [
        e::binary("state", access::STATE, "UNLOCK", "LOCK"),
        e::binary("reverse", access::STATE, "UNLOCK", "LOCK"),
        e::enum_("action", access::STATE, ["finger_not_match", "password_not_match", "reverse_lock", "reverse_lock_cancel", "locked", "lock_opened", "finger_add", "finger_delete", "password_add", "password_delete", "lock_opened_inside", "lock_opened_outside", "ring_bell", "change_language_to", "finger_open", "password_open", "door_closed"]),
    ],

    extend: [quirk_checkin_interval("1_HOUR")],
});
