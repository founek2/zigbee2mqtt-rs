// Yale YMC420-W — Digital Lock YMC 420 W
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YMC420-W").

import "local";

device(#{
    zigbee_model: ["YMC420", "YMC 420", "YMC420 W", "YMC 420 W"],
    model: "YMC420-W",
    vendor: "Yale",
    description: "Digital Lock YMC 420 W",

    exposes: [
        e::action(["password_unlock", "unlock", "auto_lock", "rfid_unlock", "fingerprint_unlock", "unlock_failure_invalid_pin_or_id", "unlock_failure_invalid_schedule", "one_touch_lock", "key_lock", "key_unlock", "schedule_lock", "schedule_unlock", "manual_lock", "manual_unlock", "non_access_user_operational_event"]),
    ],

    from_zigbee: [local::fz_ymc_action()],

    extend: [
        local::lock_extend(),
    ],
});
