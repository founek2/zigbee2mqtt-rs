// Custom devices (DiY) LYWSD03MMC — Xiaomi temperature & humidity sensor with custom firmware
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "LYWSD03MMC").

device(#{
    zigbee_model: ["LYWSD03MMC"],
    model: "LYWSD03MMC",
    vendor: "Custom devices (DiY)",
    description: "Xiaomi temperature & humidity sensor with custom firmware",
    ota: true,

    extend: [
        quirk_add_endpoint_cluster(#{ endpoint_id: 1, output_clusters: [], input_clusters: ["genPowerCfg", "msTemperatureMeasurement", "msRelativeHumidity", "hvacUserInterfaceCfg"] }),
        battery(),
        temperature(#{ reporting: #{ min: 10, max: 300, change: 10 } }),
        humidity(#{ reporting: #{ min: 10, max: 300, change: 50 } }),
        enum_lookup(#{ name: "temperature_display_mode", lookup: [["celsius", 0], ["fahrenheit", 1]], cluster: "hvacUserInterfaceCfg", attribute: "tempDisplayMode", description: "The units of the temperature displayed on the device screen." }),
        binary(#{ name: "show_smiley", value_on: ["SHOW", 1], value_off: ["HIDE", 0], cluster: "hvacUserInterfaceCfg", attribute: #{ id: 16, type: 16 }, description: "Whether to show a smiley on the device screen." }),
        binary(#{ name: "enable_display", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "hvacUserInterfaceCfg", attribute: #{ id: 17, type: 16 }, description: "Whether to turn display on/off." }),
        numeric(#{ name: "temperature_calibration", unit: "°C", cluster: "msTemperatureMeasurement", attribute: #{ id: 16, type: 41 }, value_min: -100, value_max: 100, value_step: 0.01, scale: 100, description: "The temperature calibration offset is set in 0.01° steps." }),
        numeric(#{ name: "humidity_calibration", unit: "%", cluster: "msRelativeHumidity", attribute: #{ id: 16, type: 41 }, value_min: -100, value_max: 100, value_step: 0.01, scale: 100, description: "The humidity calibration offset is set in 0.01 % steps." }),
        numeric(#{ name: "comfort_temperature_min", unit: "°C", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 258, type: 41 }, value_min: -100, value_max: 100, scale: 100, description: "Comfort parameters/Temperature minimum, in 0.01°C steps." }),
        numeric(#{ name: "comfort_temperature_max", unit: "°C", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 259, type: 41 }, value_min: -100, value_max: 100, scale: 100, description: "Comfort parameters/Temperature maximum, in 0.01°C steps." }),
        numeric(#{ name: "comfort_humidity_min", unit: "%", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 260, type: 33 }, value_min: 0, value_max: 100, scale: 100, description: "Comfort parameters/Humidity minimum, in 0.01% steps." }),
        numeric(#{ name: "comfort_humidity_max", unit: "%", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 261, type: 33 }, value_min: 0, value_max: 100, scale: 100, description: "Comfort parameters/Humidity maximum, in 0.01% steps." }),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 300, 10, #{ endpoint: 1 }),
        zcl::report("msRelativeHumidity", "measuredValue", 10, 300, 50, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::attempt([
            zcl::read("hvacThermostat", [0x0010, 0x0011, 0x0102, 0x0103, 0x0104, 0x0105], #{ endpoint: 1 }),
            zcl::read("msTemperatureMeasurement", [0x0010], #{ endpoint: 1 }),
            zcl::read("msRelativeHumidity", [0x0010], #{ endpoint: 1 }),
        ]),
    ],
});
