// Third Reality 3RTHS0324Z — Temperature and Humidity Sensor Lite Gen2
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RTHS0324Z").

device(#{
    zigbee_model: ["3RTHS0324Z"],
    model: "3RTHS0324Z",
    vendor: "Third Reality",
    description: "Temperature and Humidity Sensor Lite Gen2",
    ota: true,

    extend: [
        custom_cluster("3rSpecialCluster", 65281, #{ "celsiusDegreeCalibration": #{ id: 49, type: 41, manufacturer_code: 5127 }, "humidityCalibration": #{ id: 50, type: 41, manufacturer_code: 5127 }, "fahrenheitDegreeCalibration": #{ id: 51, type: 41, manufacturer_code: 5127 } }, #{ manufacturer_code: 5127 }),
        battery(),
        temperature(),
        humidity(),
        commands_on_off(),
        numeric(#{ name: "celsius_degree_calibration", unit: "°C", value_min: -200, value_max: 200, scale: 100, cluster: "3rSpecialCluster", attribute: "celsiusDegreeCalibration", description: "Celsius degree calibration", access: "ALL" }),
        numeric(#{ name: "humidity_calibration", unit: "%", value_min: -100, value_max: 100, scale: 100, cluster: "3rSpecialCluster", attribute: "humidityCalibration", description: "Humidity calibration", access: "ALL" }),
        numeric(#{ name: "fahrenheit_degree_calibration", unit: "°F", value_min: -200, value_max: 200, scale: 100, cluster: "3rSpecialCluster", attribute: "fahrenheitDegreeCalibration", description: "Fahrenheit degree calibration", access: "ALL" }),
    ],
});
