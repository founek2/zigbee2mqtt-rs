// Ynoa LA-PLUG-10Amp — Smart plug Zigbee 3.0
// Port of the zigbee-herdsman-converters definition (src/devices/ynoa.ts, "LA-PLUG-10Amp").

device(#{
    zigbee_model: ["ZBT-ONOFFPlug-D0009"],
    model: "LA-PLUG-10Amp",
    vendor: "Ynoa",
    description: "Smart plug Zigbee 3.0",

    exposes: [
        e::switch_(),
        e::power(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 1, #{ endpoint: 1 }),
    ],
});
