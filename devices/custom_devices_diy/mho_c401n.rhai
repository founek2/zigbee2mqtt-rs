// Custom devices (DiY) MHO-C401N — Xiaomi temperature & humidity sensor with custom firmware
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "MHO-C401N").

device(#{
    zigbee_model: ["MHO-C401N"],
    model: "MHO-C401N",
    vendor: "Custom devices (DiY)",
    description: "Xiaomi temperature & humidity sensor with custom firmware",
    ota: true,

    extend: [
        quirk_add_endpoint_cluster(#{ endpoint_id: 1, output_clusters: ["hvacUserInterfaceCfg"], input_clusters: ["genPowerCfg", "msTemperatureMeasurement", "msRelativeHumidity", "hvacUserInterfaceCfg"] }),
        battery(),
        temperature(#{ reporting: #{ min: 10, max: 300, change: 10 } }),
        humidity(#{ reporting: #{ min: 10, max: 300, change: 50 } }),
        enum_lookup(#{ name: "temperature_display_mode", lookup: [["celsius", 0], ["fahrenheit", 1]], cluster: "hvacUserInterfaceCfg", attribute: "tempDisplayMode", description: "The units of the temperature displayed on the device screen." }),
        binary(#{ name: "show_smile", value_on: ["HIDE", 1], value_off: ["SHOW", 0], cluster: "hvacUserInterfaceCfg", attribute: "programmingVisibility", description: "Whether to show a smile on the device screen." }),
        numeric(#{ name: "temperature_calibration", unit: "C", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 256, type: 40 }, value_min: -12.7, value_max: 12.7, value_step: 0.1, scale: 10, description: "The temperature calibration, in 0.1° steps. Requires v0.1.1.6 or newer." }),
        numeric(#{ name: "humidity_calibration", unit: "%", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 257, type: 40 }, value_min: -12.7, value_max: 12.7, value_step: 0.1, scale: 10, description: "The humidity offset is set in 0.1 % steps. Requires v0.1.1.6 or newer." }),
        numeric(#{ name: "comfort_temperature_min", unit: "C", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 258, type: 40 }, value_min: -127, value_max: 127, description: "Comfort parameters/Temperature minimum, in 1° steps. Requires v0.1.1.7 or newer." }),
        numeric(#{ name: "comfort_temperature_max", unit: "C", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 259, type: 40 }, value_min: -127, value_max: 127, description: "Comfort parameters/Temperature maximum, in 1° steps. Requires v0.1.1.7 or newer." }),
        numeric(#{ name: "comfort_humidity_min", unit: "%", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 260, type: 32 }, value_min: 0, value_max: 100, description: "Comfort parameters/Humidity minimum, in 1% steps. Requires v0.1.1.7 or newer." }),
        numeric(#{ name: "comfort_humidity_max", unit: "%", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 261, type: 32 }, value_min: 0, value_max: 100, description: "Comfort parameters/Humidity maximum, in 1% steps. Requires v0.1.1.7 or newer." }),
    ],
});
