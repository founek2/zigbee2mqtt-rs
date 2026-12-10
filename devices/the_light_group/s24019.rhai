// The Light Group S24019 — SLC SmartOne led dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/the_light_group.ts, "S24019").

device(#{
    zigbee_model: ["S24019"],
    model: "S24019",
    vendor: "The Light Group",
    description: "SLC SmartOne led dimmer",

    exposes: [
        e::light().with_brightness().with_level_config(),
    ],

    from_zigbee: [fz::on_off(), fz::brightness(), fz::metering(), fz::electrical_measurement()],
    to_zigbee: [tz::light_onoff_brightness(), tz::level_config()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genLevelCtrl", "currentLevel", 1, 3600, 1, #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 1000, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 100, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 100, #{ endpoint: 1 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 1 }),
    ],
});
