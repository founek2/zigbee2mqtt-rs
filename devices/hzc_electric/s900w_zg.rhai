// HZC Electric S900W-ZG — Water leak sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hzc_electric.ts, "S900W-ZG").

device(#{
    zigbee_model: ["WaterLeakageSensor-ZB3.0"],
    model: "S900W-ZG",
    vendor: "HZC Electric",
    description: "Water leak sensor",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
