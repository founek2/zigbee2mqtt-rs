// ORVIBO ST20 — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "ST20").

device(#{
    zigbee_model: ["b467083cfc864f5e826459e5d8ea6079"],
    model: "ST20",
    vendor: "ORVIBO",
    description: "Temperature & humidity sensor",

    exposes: [
        e::humidity(),
        e::temperature(),
        e::battery(),
    ],

    from_zigbee: [fz::humidity(), fz::temperature(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 2 }),
        zcl::bind("genPowerCfg", #{ endpoint: 2 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::humidity(#{ endpoint: 2 }),
        reporting::battery_voltage(#{ endpoint: 2 }),
        reporting::battery_percentage_remaining(#{ endpoint: 2 }),
    ],
});
