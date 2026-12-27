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
        reporting::battery_voltage(#{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
    ],
});
