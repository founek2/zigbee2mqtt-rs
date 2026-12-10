// Heiman HS1RC-EM — Smart remote controller
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1RC-EM").

device(#{
    fingerprint: [
        #{ model_id: "RC-EM", manufacturer_name: "HEIMAN" },
    ],
    model: "HS1RC-EM",
    vendor: "Heiman",
    description: "Smart remote controller",

    exposes: [
        e::battery(),
        e::action(["emergency", "disarm", "arm_partial_zones", "arm_all_zones"]),
    ],

    from_zigbee: [fz::battery(), fz::command_arm(), fz::command_emergency()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
