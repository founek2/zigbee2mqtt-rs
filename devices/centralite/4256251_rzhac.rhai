// Centralite 4256251-RZHAC — White Swiss power outlet switch with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/centralite.ts, "4256251-RZHAC").

device(#{
    zigbee_model: ["4256251-RZHAC"],
    model: "4256251-RZHAC",
    vendor: "Centralite",
    description: "White Swiss power outlet switch with power meter",

    exposes: [
        e::switch_(),
        e::power(),
        e::voltage(),
        e::current(),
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
    ],
});
