// Iris 3210-L — Smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/iris.ts, "3210-L").

device(#{
    zigbee_model: ["3210-L"],
    model: "3210-L",
    vendor: "Iris",
    description: "Smart plug",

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
        zcl::read("haElectricalMeasurement", ["acCurrentMultiplier", "acCurrentDivisor"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1, change: 2 }),
        reporting::rms_current(#{ endpoint: 1, change: 10 }),
        reporting::active_power(#{ endpoint: 1 }),
    ],
});
