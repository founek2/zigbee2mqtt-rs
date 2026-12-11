// Climax KP-23EL-ZBS-ACE — Remote Keypad
// Port of the zigbee-herdsman-converters definition (src/devices/climax.ts, "KP-23EL-ZBS-ACE").

device(#{
    zigbee_model: ["KP-ACE_00.00.03.12TC", "KP-ACE_00.00.03.11TC"],
    model: "KP-23EL-ZBS-ACE",
    vendor: "Climax",
    description: "Remote Keypad",

    exposes: [
        e::battery_low(),
        e::tamper(),
        e::action(["emergency", "panic", "disarm", "arm_all_zones", "arm_day_zones"]),
    ],

    from_zigbee: [#{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"], convert: |msg, meta| { let z = msg.data.zonestatus; #{ tamper: (z & 4) > 0, battery_low: (z & 8) > 0, restore_reports: (z & 32) > 0 } } }, fz::battery(), fz::command_arm(), fz::command_panic(), fz::command_emergency()],
});
