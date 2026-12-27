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
        reporting::on_off(#{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentMultiplier", "acCurrentDivisor"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1, change: 2 }),
        reporting::rms_current(#{ endpoint: 1, change: 10 }),
        reporting::active_power(#{ endpoint: 1, change: 2 }),
    ],
});
