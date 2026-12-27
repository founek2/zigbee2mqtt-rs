// Heiman HS3HT — Temperature & humidity sensor with display
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS3HT").

device(#{
    zigbee_model: ["HS3HT-EFA-3.0"],
    model: "HS3HT",
    vendor: "Heiman",
    description: "Temperature & humidity sensor with display",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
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
