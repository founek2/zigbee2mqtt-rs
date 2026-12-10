// ADEO LDSENK09 — Security system key fob
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "LDSENK09").

device(#{
    zigbee_model: ["LDSENK09"],
    model: "LDSENK09",
    vendor: "ADEO",
    description: "Security system key fob",

    exposes: [
        e::action(["panic", "disarm", "arm_partial_zones", "arm_all_zones"]),
    ],

    from_zigbee: [fz::command_arm(), fz::command_panic()],

    extend: [
        ias_arm_command_default_response(),
    ],
});
