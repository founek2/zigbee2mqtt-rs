// Onesti Products AS easyCodeTouch_v1 — Zigbee module for EasyAccess code touch series
// Port of the zigbee-herdsman-converters definition (src/devices/onesti.ts, "easyCodeTouch_v1").

import "local";

device(#{
    zigbee_model: ["easyCodeTouch_v1", "EasyCodeTouch", "EasyFingerTouch"],
    model: "easyCodeTouch_v1",
    vendor: "Onesti Products AS",
    description: "Zigbee module for EasyAccess code touch series",
    pin_code_count: 1000,

    exposes: [
        e::lock(),
        e::battery(),
        e::sound_volume(),
        e::voltage(),
        e::enum_("last_unlock_source", access::STATE, local::sources()).with_description("Last unlock source"),
        e::text("last_unlock_user", access::STATE).with_description("Last unlock user (slot number)"),
        e::enum_("last_lock_source", access::STATE, local::sources()).with_description("Last lock source"),
        e::text("last_lock_user", access::STATE).with_description("Last lock user (slot number)"),
        e::text("last_used_pin_code", access::STATE).with_description("Last used pin code (actual digits)"),
        e::binary("auto_relock", access::STATE_SET, true, false).with_description("Auto relock after 7 seconds."),
        e::numeric("auto_relock_time", access::STATE).with_unit("s").with_description("Auto relock delay in seconds"),
        e::numeric("num_pin_users", access::STATE).with_description("Number of PIN code users supported"),
        e::numeric("min_pin_length", access::STATE).with_description("Minimum PIN code length"),
        e::numeric("max_pin_length", access::STATE).with_description("Maximum PIN code length"),
        e::pincode(),
        e::text("last_successful_pincode_clear", access::STATE).with_description("Last deleted Pincode"),
        e::text("last_successful_pincode_save", access::STATE).with_description("Last saved Pincode"),
    ],

    from_zigbee: [
        local::fz_lock_actions(),
        fz::lock_set_pin_code_response(),
        fz::lock(),
        fz::lock_operation_event(),
        fz::battery(#{ dont_divide_percentage: true }),
        fz::lock_programming_event(),
        local::fz_easycodetouch_action(),
    ],
    to_zigbee: [tz::lock(), local::tz_auto_relock(), tz::lock_sound_volume(), tz::pincode_lock()],

    configure: [
        zcl::bind("closuresDoorLock", #{ endpoint: 11 }),
        zcl::bind("genPowerCfg", #{ endpoint: 11 }),
        reporting::lock_state(#{ endpoint: 11 }),
        reporting::battery_percentage_remaining(#{ endpoint: 11 }),
        zcl::read("closuresDoorLock", ["lockState", "soundVolume"], #{ endpoint: 11 }),
        zcl::optional(zcl::read("closuresDoorLock", ["numOfPinUsersSupported", "minPinLen", "maxPinLen"], #{ endpoint: 11 })),
        zcl::set_power_source("Battery"),
    ],
});
