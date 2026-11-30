// Aurora Lighting AU-A1ZBPIA — Aurora smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1ZBPIA").

device(#{
    zigbee_model: ["SmartPlug51AU"],
    model: "AU-A1ZBPIA",
    vendor: "Aurora Lighting",
    description: "Aurora smart plug",
    endpoints: #{ "default": 2 },

    exposes: [
        e::switch_(),
        e::power(),
        e::voltage(),
        e::current(),
        e::device_temperature(),
        e::energy(),
    ],

    from_zigbee: [fz::identify(), fz::on_off(), fz::electrical_measurement(), fz::metering(), fz::device_temperature()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genIdentify", #{ endpoint: 2 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 2 }),
        zcl::bind("seMetering", #{ endpoint: 2 }),
        zcl::bind("genDeviceTempCfg", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
        zcl::report("genDeviceTempCfg", "currentTemperature", 300, 3600, 1, #{ endpoint: 2 }),
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 2 }),
        zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 2 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 500, #{ endpoint: 2 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 500, #{ endpoint: 2 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 5, #{ endpoint: 2 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 2 }),
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 500, #{ endpoint: 2 }),
    ],
});
