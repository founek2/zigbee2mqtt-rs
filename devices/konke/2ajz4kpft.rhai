// Konke 2AJZ4KPFT — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/konke.ts, "2AJZ4KPFT").

device(#{
    zigbee_model: ["3AFE140103020000", "3AFE220103020000"],
    model: "2AJZ4KPFT",
    vendor: "Konke",
    description: "Temperature and humidity sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
    ],
});
