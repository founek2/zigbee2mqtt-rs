// Sinopé WL4200S — Zigbee smart water leak detector with external sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sinope.ts, "WL4200S").

device(#{
    zigbee_model: ["WL4200S"],
    model: "WL4200S",
    vendor: "Sinopé",
    description: "Zigbee smart water leak detector with external sensor",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::temperature(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::temperature(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1, min: 600, max: 65000, change: 100 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        reporting::battery_alarm_state(#{ endpoint: 1 }),
    ],
});
