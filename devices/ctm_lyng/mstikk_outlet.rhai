// CTM Lyng mStikk_Outlet — mStikk OP, wall socket
// Port of the zigbee-herdsman-converters definition (src/devices/ctm.ts, "mStikk_Outlet").

device(#{
    zigbee_model: ["mStikk Outlet", "mStikk 16A", "mStikk 25A", "Tavlerele 25A"],
    model: "mStikk_Outlet",
    vendor: "CTM Lyng",
    description: "mStikk OP, wall socket",
    ota: true,

    exposes: [
        e::power(),
        e::current(),
        e::voltage(),
        e::switch_(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentMultiplier", "acCurrentDivisor"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 1 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 100, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 1 }),
    ],
});
