// Heiman HS3AQ — Smart air quality monitor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS3AQ").

device(#{
    zigbee_model: ["HS3AQ-EFA-3.0"],
    model: "HS3AQ",
    vendor: "Heiman",
    description: "Smart air quality monitor",

    exposes: [
        e::co2(),
        e::battery(),
        e::humidity(),
        e::temperature(),
    ],

    from_zigbee: [fz::co2(), fz::humidity(), fz::battery(), fz::temperature()],
    poll: [#{ interval: 86400, actions: [zcl::write_local_time(1)] }],

    configure: [
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msCO2", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1, min: 1, max: 300, change: 10 }),
        reporting::humidity(#{ endpoint: 1, min: 1, max: 300, change: 10 }),
        reporting::co2(#{ endpoint: 1, min: 5, max: 300, change: 5e-05 }),
    ],
});
