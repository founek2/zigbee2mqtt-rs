// Onesti Products AS NimlyCodePRO — Zigbee module for Nimly Code PRO
// Port of the zigbee-herdsman-converters definition (src/devices/onesti.ts, "NimlyCodePRO"):
// fzLocal.nimly_pro_lock_actions, nimly_set_pin_code_response, nimly_clear_pin_code_response,
// tzLocal.easycode_auto_relock and nimly_pincode_lock. The user of the last pin code request is
// kept in the store until the lock answers it.

import "local";

// nimly_set_pin_code_response / nimly_clear_pin_code_response: the answered user from the store
fn pin_code_response(msg, meta, action) {
    if msg.data.status != 0 {
        store_clear(meta, "nimly_last_pin_user");
        return ();
    }
    let user = store_get(meta, "nimly_last_pin_user");
    let result = #{ action: action };
    if user != () {
        result.action_user = user;
        store_clear(meta, "nimly_last_pin_user");
    }
    result
}

device(#{
    zigbee_model: ["NimlyCodePRO"],
    model: "NimlyCodePRO",
    vendor: "Onesti Products AS",
    description: "Zigbee module for Nimly Code PRO",
    pin_code_count: 50,

    from_zigbee: [
        local::fz_lock_actions(),
        #{ cluster: "closuresDoorLock", types: ["commandSetPinCodeRsp"],
           convert: |msg, meta| pin_code_response(msg, meta, "pin_code_added") },
        #{ cluster: "closuresDoorLock", types: ["commandClearPinCodeRsp"],
           convert: |msg, meta| pin_code_response(msg, meta, "pin_code_deleted") },
        fz::lock(),
        fz::lock_operation_event(),
        fz::battery(#{ dont_divide_percentage: true }),
        fz::lock_programming_event(),
    ],

    to_zigbee: [
        tz::lock(),
        local::tz_auto_relock(),
        tz::lock_auto_relock_time(),
        tz::lock_sound_volume(),
        // nimly_pincode_lock: tz.pincode_lock, the user kept for the lock's answer
        #{ key: ["pin_code"], convert_set: |key, value, meta| {
            store_put(meta, "nimly_last_pin_user", if type_of(value) == "map" { value.user } else { () });
            tz::pincode_lock().convert_set(key, value, meta)
        } },
    ],

    configure: [
        zcl::bind("closuresDoorLock", #{ endpoint: 11 }),
        zcl::bind("genPowerCfg", #{ endpoint: 11 }),
        reporting::lock_state(#{ endpoint: 11 }),
        reporting::battery_percentage_remaining(#{ endpoint: 11 }),
        reporting::battery_voltage(#{ endpoint: 11 }),
        zcl::read("closuresDoorLock", ["lockState", "soundVolume", "autoRelockTime"], #{ endpoint: 11 }),
        zcl::optional(zcl::read("closuresDoorLock", ["numOfPinUsersSupported", "minPinLen", "maxPinLen"], #{ endpoint: 11 })),
        zcl::set_power_source("Battery"),
    ],

    exposes: [
        e::lock(),
        e::battery(),
        e::sound_volume(),
        e::numeric("voltage", access::STATE).with_unit("mV").with_description("Battery voltage"),
        e::enum_("last_unlock_source", access::STATE, local::sources()).with_description("Last unlock source"),
        e::text("last_unlock_user", access::STATE).with_description("Last unlock user (slot number)"),
        e::enum_("last_lock_source", access::STATE, local::sources()).with_description("Last lock source"),
        e::text("last_lock_user", access::STATE).with_description("Last lock user (slot number)"),
        e::text("last_used_pin_code", access::STATE).with_description("Last used pin code (actual digits)"),
        e::text("action", access::STATE).with_description("Last action"),
        e::numeric("action_user", access::STATE).with_description("User slot that triggered the last action"),
        e::enum_("action_source_name", access::STATE, local::sources()).with_description("Source of the last action"),
        e::binary("auto_relock", access::STATE_SET, true, false).with_description("Auto relock after 7 seconds."),
        e::numeric("auto_relock_time", access::STATE_SET).with_unit("s").with_value_min(0).with_value_max(255)
            .with_description("Auto relock delay in seconds"),
        e::numeric("num_pin_users", access::STATE).with_description("Number of PIN code users supported"),
        e::numeric("min_pin_length", access::STATE).with_description("Minimum PIN code length"),
        e::numeric("max_pin_length", access::STATE).with_description("Maximum PIN code length"),
        e::pincode(),
        e::text("last_successful_pincode_clear", access::STATE).with_description("Last deleted Pincode"),
        e::text("last_successful_pincode_save", access::STATE).with_description("Last saved Pincode"),
    ],
});
