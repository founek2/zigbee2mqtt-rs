// Heiman HM1RC-2-E — Smart remote controller
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HM1RC-2-E").

device(#{
    fingerprint: [
        #{ model_id: "RC-EF-3.0", manufacturer_name: "HEIMAN" },
    ],
    model: "HM1RC-2-E",
    vendor: "Heiman",
    description: "Smart remote controller",

    exposes: [
        e::battery(),
        e::action(["emergency", "disarm", "arm_day_zones", "arm_all_zones"]),
    ],

    from_zigbee: [fz::battery(), fz::command_arm(), fz::command_emergency()],

    extend: [
        ias_arm_command_default_response(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
