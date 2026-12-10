// Centralite 4257050-RZHAC — 3-Series smart outlet
// Port of the zigbee-herdsman-converters definition (src/devices/centralite.ts, "4257050-RZHAC").

device(#{
    zigbee_model: ["4257050-RZHAC"],
    model: "4257050-RZHAC",
    vendor: "Centralite",
    description: "3-Series smart outlet",

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::attempt([
            zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 1 }),
            zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        ], [
            zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1, acPowerMultiplier: 1, acPowerDivisor: 10 }, #{ endpoint: 1 }),
        ]),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 2, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 10, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 2, #{ endpoint: 1 }),
    ],
});
