// Feibit NZRC106W-M2 — Security Remote
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "NZRC106W-M2").

device(#{
    zigbee_model: ["FNB56-ZRC06FB2.0"],
    model: "NZRC106W-M2",
    vendor: "Feibit",
    description: "Security Remote",

    exposes: [
        e::battery(),
        e::action(["panic", "disarm", "arm_day_zones", "arm_all_zones"]),
    ],

    from_zigbee: [fz::command_arm(), fz::battery()],

    extend: [
        ias_arm_command_default_response(),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
    ],
});
