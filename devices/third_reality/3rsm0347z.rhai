// Third Reality 3RSM0347Z — Smart Soil Moisture Sensor Gen2
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RSM0347Z").

device(#{
    zigbee_model: ["3RSM0347Z"],
    model: "3RSM0347Z",
    vendor: "Third Reality",
    description: "Smart Soil Moisture Sensor Gen2",
    ota: true,

    extend: [
        battery(),
        temperature(),
        numeric(#{ name: "soil_moisture", cluster: "msSoilMoisture", attribute: "measuredValue", reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 100 }, description: "Measured soil moisture value", unit: "%", scale: 100, access: "STATE_GET" }),
        custom_cluster("3rSoilGen2SpecialCluster", 65281, #{ "celsiusDegreeCalibration": #{ id: 49, type: 41, manufacturer_code: 5127 }, "humidityCalibration": #{ id: 50, type: 41, manufacturer_code: 5127 }, "fahrenheitDegreeCalibration": #{ id: 51, type: 41, manufacturer_code: 5127 } }, #{ manufacturer_code: 5127 }),
        numeric(#{ name: "celsius_degree_calibration", unit: "°C", value_min: -200, value_max: 200, scale: 100, cluster: "3rSoilGen2SpecialCluster", attribute: "celsiusDegreeCalibration", description: "Celsius degree calibration", access: "ALL" }),
        numeric(#{ name: "humidity_calibration", unit: "%", value_min: -100, value_max: 100, scale: 100, cluster: "3rSoilGen2SpecialCluster", attribute: "humidityCalibration", description: "Humidity calibration", access: "ALL" }),
        numeric(#{ name: "fahrenheit_degree_calibration", unit: "°F", value_min: -200, value_max: 200, scale: 100, cluster: "3rSoilGen2SpecialCluster", attribute: "fahrenheitDegreeCalibration", description: "Fahrenheit degree calibration", access: "ALL" }),
    ],
});
