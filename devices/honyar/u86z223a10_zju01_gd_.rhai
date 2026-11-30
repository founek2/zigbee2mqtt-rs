// Honyar U86Z223A10-ZJU01(GD) — Smart power socket 10A with USB (with power monitoring)
// Port of the zigbee-herdsman-converters definition (src/devices/honyar.ts, "U86Z223A10-ZJU01(GD)").

device(#{
    zigbee_model: ["HY0157"],
    model: "U86Z223A10-ZJU01(GD)",
    vendor: "Honyar",
    description: "Smart power socket 10A with USB (with power monitoring)",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["energy", "current", "voltage", "power"],

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("haElectricalMeasurement", "activePower", 10, 3600, 10, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 10, 3600, 50, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 10, 3600, 10, #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 10, 3600, 257, #{ endpoint: 1 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 1000, multiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acVoltageMultiplier: 1, acVoltageDivisor: 10, acCurrentMultiplier: 1, acCurrentDivisor: 1000, acPowerMultiplier: 1, acPowerDivisor: 10 }, #{ endpoint: 1 }),
    ],
});
