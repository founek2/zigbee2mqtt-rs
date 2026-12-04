// Aqara ZNMS12LM — Smart door lock S2
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.lock.acn02").

device(#{
    zigbee_model: ["lumi.lock.acn02"],
    model: "ZNMS12LM",
    vendor: "Aqara",
    description: "Smart door lock S2",
    ota: true,
    device_type: "EndDevice",

    from_zigbee: [
        lumi::fz_basic(#{ voltage_to_percentage: #{ min: 3000, max: 4200 } }),
        lumi::fz_door_lock_report(),
        lumi::fz_door_lock_low_battery(),
    ],
    to_zigbee: [],
    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::battery_low(),
        e::binary("state", access::STATE, "UNLOCK", "LOCK"),
        e::binary("reverse", access::STATE, "UNLOCK", "LOCK"),
        e::enum_("action", access::STATE, ["finger_not_match", "password_not_match", "reverse_lock", "reverse_lock_cancel", "locked", "lock_opened", "finger_add", "finger_delete", "password_add", "password_delete", "lock_opened_inside", "lock_opened_outside", "ring_bell", "change_language_to", "finger_open", "password_open", "door_closed"]),
    ],

    extend: [quirk_checkin_interval("1_HOUR"), lumi::zigbee_ota()],
});
