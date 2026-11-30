// Trust ZWLD-100 — Water leakage detector
// Port of the zigbee-herdsman-converters definition (src/devices/trust.ts, "ZWLD-100").

device(#{
    zigbee_model: ["WATER_TPV14"],
    model: "ZWLD-100",
    vendor: "Trust",
    description: "Water leakage detector",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
