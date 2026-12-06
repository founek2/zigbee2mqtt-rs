// SmartThings WTR-UK-V2 — Water leak sensor (2015 model)
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "WTR-UK-V2").

device(#{
    zigbee_model: ["3315-Seu"],
    model: "WTR-UK-V2",
    vendor: "SmartThings",
    description: "Water leak sensor (2015 model)",

    exposes: [
        e::temperature(),
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::ias_water_leak_alarm_1(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
