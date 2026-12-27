// ShinaSystem TSM-300ZB — SiHAS temperature/humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "TSM-300ZB").

device(#{
    zigbee_model: ["TSM-300Z"],
    model: "TSM-300ZB",
    vendor: "ShinaSystem",
    description: "SiHAS temperature/humidity sensor",
    ota: true,

    exposes: [
        e::temperature(),
        e::humidity(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), fz::battery(#{ voltage_to_percentage: "3V_2100" })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1, min: 30, max: 300, change: 30 }),
        reporting::humidity(#{ endpoint: 1, min: 30, max: 3600, change: 50 }),
        reporting::battery_voltage(#{ endpoint: 1, min: 30, max: 21600, change: 1 }),
    ],
});
