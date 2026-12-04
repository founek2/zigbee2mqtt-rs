// Centralite 3200-fr — Smart outlet
// Port of the zigbee-herdsman-converters definition (src/devices/centralite.ts, "3200-fr").

device(#{
    zigbee_model: ["3200-fr", "3200-de", "3200-gb"],
    model: "3200-fr",
    vendor: "Centralite",
    description: "Smart outlet",
    white_label: [
        #{ vendor: "Centralite", model: "3200-de", fingerprint: [#{ model_id: "3200-de" }] },
        #{ vendor: "Centralite", model: "3200-gb", fingerprint: [#{ model_id: "3200-gb" }] },
    ],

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
        zcl::read("haElectricalMeasurement", ["acCurrentMultiplier", "acCurrentDivisor"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 2, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 10, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 2, #{ endpoint: 1 }),
    ],
});
