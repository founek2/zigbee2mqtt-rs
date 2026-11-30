// Tuya LKTMZL02-z — Temperature & Humidity Sensor (pvvx/ZigbeeTLc)
// Port of the zigbee-herdsman-converters definition (src/devices/zigbeetlc.ts, "LKTMZL02-z").

device(#{
    zigbee_model: ["LKTMZL02-z"],
    model: "LKTMZL02-z",
    vendor: "Tuya",
    description: "Temperature & Humidity Sensor (pvvx/ZigbeeTLc)",
    ota: true,

    extend: [
        temperature(#{ reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 10 } }),
        humidity(),
        binary(#{ name: "enable_display", value_on: [true, 0], value_off: [false, 1], cluster: "hvacUserInterfaceCfg", attribute: #{ id: 262, type: 48 }, description: "Whether to enable the device display." }),
        enum_lookup(#{ name: "temperature_display_mode", lookup: [["celsius", 0], ["fahrenheit", 1]], cluster: "hvacUserInterfaceCfg", attribute: "tempDisplayMode", description: "The unit of the temperature displayed on the device screen." }),
        numeric(#{ name: "temperature_calibration", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 256, type: 41 }, description: "Offset to add/subtract to the reported temperature (default 0°C).", unit: "°C", value_min: -50, value_max: 50, value_step: 0.01, scale: 100 }),
        numeric(#{ name: "humidity_calibration", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 257, type: 41 }, description: "Offset to add/subtract to the reported relative humidity (default 0%).", unit: "%", value_min: -50, value_max: 50, value_step: 0.01, scale: 100 }),
        numeric(#{ name: "measurement_interval", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 263, type: 32 }, description: "Configure sensor measurement interval (default 10 seconds).", unit: "s", value_min: 3, value_max: 255 }),
        battery(#{ voltage: true }),
    ],
});
