// MiaoMiaoCe MHO-C401 — Temperature and Humidity Monitor (pvvx/ZigbeeTLc)
// Port of the zigbee-herdsman-converters definition (src/devices/zigbeetlc.ts, "MHO-C401").

device(#{
    zigbee_model: ["MHO-C401-z", "MHO-C401-bz", "MHO-C401N-z", "MHO-C401N-bz"],
    model: "MHO-C401",
    vendor: "MiaoMiaoCe",
    description: "Temperature and Humidity Monitor (pvvx/ZigbeeTLc)",
    ota: true,

    extend: [
        temperature(#{ reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 10 } }),
        humidity(),
        binary(#{ name: "enable_display", value_on: [true, 0], value_off: [false, 1], cluster: "hvacUserInterfaceCfg", attribute: #{ id: 262, type: 48 }, description: "Whether to enable the device display." }),
        enum_lookup(#{ name: "temperature_display_mode", lookup: [["celsius", 0], ["fahrenheit", 1]], cluster: "hvacUserInterfaceCfg", attribute: "tempDisplayMode", description: "The unit of the temperature displayed on the device screen." }),
        binary(#{ name: "comfort_smiley", value_on: [true, 0], value_off: [false, 1], cluster: "hvacUserInterfaceCfg", attribute: #{ id: 2, type: 48 }, description: "Whether to show a comfort indicator on the device screen." }),
        numeric(#{ name: "comfort_temperature_min", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 258, type: 41 }, description: "Minimum temperature that is considered comfortable (default 20.00°C).", unit: "°C", value_min: -50, value_max: 120, value_step: 0.01, scale: 100 }),
        numeric(#{ name: "comfort_temperature_max", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 259, type: 41 }, description: "Maximum temperature that is considered comfortable (default 25.00°C).", unit: "°C", value_min: -50, value_max: 120, value_step: 0.01, scale: 100 }),
        numeric(#{ name: "comfort_humidity_min", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 260, type: 33 }, description: "Minimum relative humidity that is considered comfortable (default 40.00%)", unit: "%", value_min: 0, value_max: 100, scale: 100 }),
        numeric(#{ name: "comfort_humidity_max", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 261, type: 33 }, description: "Maximum relative humidity that is considered comfortable (default 60.00%).", unit: "%", value_min: 0, value_max: 100, scale: 100 }),
        numeric(#{ name: "temperature_calibration", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 256, type: 41 }, description: "Offset to add/subtract to the reported temperature (default 0°C).", unit: "°C", value_min: -50, value_max: 50, value_step: 0.01, scale: 100 }),
        numeric(#{ name: "humidity_calibration", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 257, type: 41 }, description: "Offset to add/subtract to the reported relative humidity (default 0%).", unit: "%", value_min: -50, value_max: 50, value_step: 0.01, scale: 100 }),
        numeric(#{ name: "measurement_interval", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 263, type: 32 }, description: "Configure sensor measurement interval (default 10 seconds).", unit: "s", value_min: 3, value_max: 255 }),
        battery(#{ voltage: true }),
    ],
});
