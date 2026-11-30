// Heiman HS1WL/HS3WL — Water leakage sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1WL/HS3WL").

device(#{
    zigbee_model: ["WaterSensor-N", "WaterSensor-EM", "WaterSensor-N-3.0", "WaterSensor-EF-3.0", "WATER_TPV13", "TY0207"],
    model: "HS1WL/HS3WL",
    vendor: "Heiman",
    description: "Water leakage sensor",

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
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
