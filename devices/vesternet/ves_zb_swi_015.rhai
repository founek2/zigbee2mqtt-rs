// Vesternet VES-ZB-SWI-015 — Zigbee 2 channel switch
// Port of the zigbee-herdsman-converters definition (src/devices/vesternet.ts, "VES-ZB-SWI-015").

device(#{
    fingerprint: [
        #{ model_id: "ON/OFF(2CH)", sw_build_id: "2.5.3_r2" },
        #{ model_id: "ON/OFF(2CH)", sw_build_id: "2.9.2_r3" },
    ],
    model: "VES-ZB-SWI-015",
    vendor: "Vesternet",
    description: "Zigbee 2 channel switch",
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG9101SAC-HP-SWITCH-2CH" },
    ],
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power", "energy", "current", "voltage"],

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
        e::enum_("power_on_behavior", access::ALL, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering(), fz::power_on_behavior()],
    to_zigbee: [tz::on_off(), tz::power_on_behavior()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
        zcl::if_device(#{ sw_build_id: ["2.9.2_r3"] }, [
            zcl::bind("haElectricalMeasurement", #{ endpoint: 11 }),
            zcl::bind("seMetering", #{ endpoint: 11 }),
            zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 11 }),
            zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 11 }),
            zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 1, #{ endpoint: 11 }),
            zcl::report("haElectricalMeasurement", "rmsCurrent", 10, 3600, 10, #{ endpoint: 11 }),
            zcl::report("haElectricalMeasurement", "rmsVoltage", 10, 3600, 1, #{ endpoint: 11 }),
            zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 11 }),
        ], [
            zcl::if_device(#{ sw_build_id: ["2.5.3_r2"] }, [
                zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
                zcl::bind("seMetering", #{ endpoint: 1 }),
                zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 1 }),
                zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
                zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 1, #{ endpoint: 1 }),
                zcl::report("haElectricalMeasurement", "rmsCurrent", 10, 3600, 10, #{ endpoint: 1 }),
                zcl::report("haElectricalMeasurement", "rmsVoltage", 10, 3600, 1, #{ endpoint: 1 }),
                zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 1 }),
                zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 1 }),
            ], []),
        ]),
    ],
});
