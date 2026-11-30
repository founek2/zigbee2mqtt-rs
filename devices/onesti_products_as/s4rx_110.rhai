// Onesti Products AS S4RX-110 — Relax smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/onesti.ts, "S4RX-110").

device(#{
    zigbee_model: ["S4RX-110"],
    model: "S4RX-110",
    vendor: "Onesti Products AS",
    description: "Relax smart plug",
    endpoints: #{ "default": 2 },

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
        e::device_temperature(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering(), fz::device_temperature(), fz::identify()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genIdentify", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genDeviceTempCfg", #{ endpoint: 2 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 2 }),
        zcl::bind("seMetering", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 2 }),
        zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 2 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 1, #{ endpoint: 2 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 1, #{ endpoint: 2 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 1, #{ endpoint: 2 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 2 }),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 2 }),
        zcl::report("genDeviceTempCfg", "currentTemperature", 300, 3600, 1, #{ endpoint: 2 }),
    ],
});
