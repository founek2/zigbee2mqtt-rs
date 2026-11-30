// Sercomm SZ-ESW01-AU — Telstra smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/sercomm.ts, "SZ-ESW01-AU").

device(#{
    zigbee_model: ["SZ-ESW01-AU"],
    model: "SZ-ESW01-AU",
    vendor: "Sercomm",
    description: "Telstra smart plug",

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
        e::current(),
        e::voltage(),
    ],

    from_zigbee: [fz::on_off(), fz::metering(), fz::electrical_measurement()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 1000000, multiplier: 1 }, #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 1, #{ endpoint: 1 }),
    ],
});
