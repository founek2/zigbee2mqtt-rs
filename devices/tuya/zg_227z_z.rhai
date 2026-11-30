// Tuya ZG-227Z-z — Temperature & humidity sensor (pvvx/ZigbeeTLc)
// Port of the zigbee-herdsman-converters definition (src/devices/zigbeetlc.ts, "ZG-227Z-z").

device(#{
    zigbee_model: ["ZG-227Z-z"],
    model: "ZG-227Z-z",
    vendor: "Tuya",
    description: "Temperature & humidity sensor (pvvx/ZigbeeTLc)",
    ota: true,

    extend: [
        temperature(),
        humidity(),
        numeric(#{ name: "temperature_calibration", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 256, type: 41 }, description: "Offset to add/subtract to the reported temperature (default 0°C).", unit: "°C", value_min: -50, value_max: 50, value_step: 0.01, scale: 100 }),
        numeric(#{ name: "humidity_calibration", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 257, type: 41 }, description: "Offset to add/subtract to the reported relative humidity (default 0%).", unit: "%", value_min: -50, value_max: 50, value_step: 0.01, scale: 100 }),
        numeric(#{ name: "measurement_interval", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 263, type: 32 }, description: "Configure sensor measurement interval (default 10 seconds).", unit: "s", value_min: 3, value_max: 255 }),
        battery(#{ voltage: true }),
    ],
});
