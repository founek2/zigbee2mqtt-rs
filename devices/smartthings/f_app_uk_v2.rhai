// SmartThings F-APP-UK-V2 — Zigbee Outlet UK with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "F-APP-UK-V2").

device(#{
    zigbee_model: ["3200-Sgb"],
    model: "F-APP-UK-V2",
    vendor: "SmartThings",
    description: "Zigbee Outlet UK with power meter",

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
        zcl::read("haElectricalMeasurement", ["acCurrentMultiplier", "acCurrentDivisor"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 600, 3, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 600, 10, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 600, 40, #{ endpoint: 1 }),
    ],
});
