// Iris 3460-L — Smart button
// Port of the zigbee-herdsman-converters definition (src/devices/iris.ts, "3460-L").

device(#{
    zigbee_model: ["3460-L"],
    model: "3460-L",
    vendor: "Iris",
    description: "Smart button",

    exposes: [
        e::battery(),
        e::temperature(),
        e::action(["on", "off"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::battery(#{ voltage_to_percentage: "3V_1500_2800" }), fz::temperature()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
    ],
});
