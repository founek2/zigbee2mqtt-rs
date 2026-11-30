// Securifi PP-WHT-US — Peanut Smart Plug
// Port of the zigbee-herdsman-converters definition (src/devices/securifi.ts, "PP-WHT-US").

device(#{
    zigbee_model: ["PP-WHT-US"],
    model: "PP-WHT-US",
    vendor: "Securifi",
    description: "Peanut Smart Plug",
    ota: true,

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement()],
    to_zigbee: [tz::on_off()],

    extend: [
        custom_cluster("genScenes", 5, #{ "currentGroup": #{ id: 2, type: 33 } }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acVoltageMultiplier: 180, acVoltageDivisor: 39321, acCurrentMultiplier: 72, acCurrentDivisor: 39321, acPowerMultiplier: 10255, acPowerDivisor: 39321 }, #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 110, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 55, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 2, #{ endpoint: 1 }),
    ],
});
