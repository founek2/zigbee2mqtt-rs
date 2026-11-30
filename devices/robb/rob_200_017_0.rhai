// ROBB ROB_200-017-0 — Zigbee smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-017-0").

device(#{
    zigbee_model: ["ROB_200-017-0", "HK-PLUG-A"],
    model: "ROB_200-017-0",
    vendor: "ROBB",
    description: "Zigbee smart plug",

    exposes: [
        e::power(),
        e::current(),
        e::voltage(),
        e::switch_(),
        e::energy(),
        e::temperature(),
    ],

    from_zigbee: [fz::electrical_measurement(), fz::on_off(), fz::metering(), fz::temperature()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 1 }),
    ],
});
