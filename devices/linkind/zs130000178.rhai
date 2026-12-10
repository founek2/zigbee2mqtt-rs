// Linkind ZS130000178 — Security system key fob
// Port of the zigbee-herdsman-converters definition (src/devices/linkind.ts, "ZS130000178").

device(#{
    zigbee_model: ["ZB-KeyfodGeneric-D0001"],
    model: "ZS130000178",
    vendor: "Linkind",
    description: "Security system key fob",

    exposes: [
        e::action(["panic", "disarm", "arm_partial_zones", "arm_all_zones"]),
    ],

    from_zigbee: [fz::command_arm(), fz::command_panic()],

    extend: [
        ias_arm_command_default_response(),
    ],
});
