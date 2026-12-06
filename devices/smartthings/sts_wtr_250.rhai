// SmartThings STS-WTR-250 — Water leak sensor (2016 model)
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "STS-WTR-250").

device(#{
    zigbee_model: ["moisturev4"],
    model: "STS-WTR-250",
    vendor: "SmartThings",
    description: "Water leak sensor (2016 model)",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
        e::temperature(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }), fz::temperature()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::set_power_source("Battery"),
    ],
});
