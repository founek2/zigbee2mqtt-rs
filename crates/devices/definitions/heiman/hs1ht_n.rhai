// Heiman HS1HT-N — Smart temperature & humidity Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1HT-N").

device(#{
    zigbee_model: ["HT-N", "HT-EF-3.0"],
    model: "HS1HT-N",
    vendor: "Heiman",
    description: "Smart temperature & humidity Sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), fz::battery()],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 2 }),
        reporting::humidity(#{ endpoint: 2 }),
    ],
});
