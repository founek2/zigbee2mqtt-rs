// Heiman HS2SK_nxp — Smart metering plug
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2SK_nxp").

device(#{
    fingerprint: [
        #{ model_id: "SmartPlug-N", manufacturer_name: "HEIMAN" },
    ],
    model: "HS2SK_nxp",
    vendor: "Heiman",
    description: "Smart metering plug",

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement()],
    to_zigbee: [tz::on_off()],

    extend: [
        tuya::electricity_measurement_poll(),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
    ],
});
