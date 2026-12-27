// Woox R7048 — Smart humidity & temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/woox.ts, "R7048").

device(#{
    fingerprint: [
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_rusu2vzb" },
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_amqudjr0" },
    ],
    model: "R7048",
    vendor: "Woox",
    description: "Smart humidity & temperature sensor",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::battery(), fz::temperature(), fz::humidity()],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::humidity(#{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
    ],
});
