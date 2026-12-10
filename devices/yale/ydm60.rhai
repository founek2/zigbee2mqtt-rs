// Yale YDM60 — Digital lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YDM60").

import "local";

device(#{
    zigbee_model: ["YDM60"],
    model: "YDM60",
    vendor: "Yale",
    description: "Digital lock",

    exposes: [
        e::action(["password_unlock", "unlock", "auto_lock", "rfid_unlock", "fingerprint_unlock", "unlock_failure_invalid_pin_or_id", "unlock_failure_invalid_schedule", "one_touch_lock", "key_lock", "key_unlock", "schedule_lock", "schedule_unlock", "manual_lock", "manual_unlock", "non_access_user_operational_event"]),
    ],

    from_zigbee: [local::fz_ymc_action()],

    extend: [
        local::lock_extend(),
    ],
});
