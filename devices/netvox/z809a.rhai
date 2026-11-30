// Netvox Z809A — Power socket with power consumption monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/netvox.ts, "Z809A").

device(#{
    zigbee_model: ["Z809AE3R"],
    model: "Z809A",
    vendor: "Netvox",
    description: "Power socket with power consumption monitoring",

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
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "powerFactor", 0, 65000, 1, #{ endpoint: 1 }),
    ],
});
