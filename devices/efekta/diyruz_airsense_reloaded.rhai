// EFEKTA DIYRuZ_AirSense_Reloaded — Air quality sensor (CO2, formaldehyde, temperature, humidity, pressure)
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "DIYRuZ_AirSense_Reloaded").

device(#{
    zigbee_model: ["DIYRuZ_AirSense_Reloaded"],
    model: "DIYRuZ_AirSense_Reloaded",
    vendor: "EFEKTA",
    description: "Air quality sensor (CO2, formaldehyde, temperature, humidity, pressure)",

    extend: [
        identify(),
        numeric(#{ name: "co2", cluster: "msCO2", label: "CO2", attribute: "measuredValue", reporting: #{ min: 20, max: 600, change: 1e-06 }, description: "Measured value", unit: "ppm", scale: 1e-06, access: "STATE_GET" }),
        numeric(#{ name: "formaldehyde_concentration", unit: "ppm", cluster: "msFormaldehyde", attribute: "measuredValue", description: "Formaldehyde (CH2O) concentration", access: "STATE_GET", reporting: #{ min: 20, max: 600, change: 0.001 } }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 20, max: 1200, change: 15 }, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE_GET" }),
        numeric(#{ name: "pressure", cluster: "msPressureMeasurement", attribute: "measuredValue", reporting: #{ min: 60, max: 1800, change: 1 }, description: "The measured atmospheric pressure", unit: "kPa", scale: 10, access: "STATE_GET" }),
        numeric(#{ name: "humidity", cluster: "msRelativeHumidity", attribute: "measuredValue", reporting: #{ min: 20, max: 1200, change: 15 }, description: "Measured relative humidity", unit: "%", scale: 100, access: "STATE_GET" }),
        binary(#{ name: "co2_accurate_measurement", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 61713, type: 16 }, description: "Enable/disable accurate CO2 measurement mode", access: "ALL" }),
        binary(#{ name: "co2_automatic_calibration", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 514, type: 16 }, description: "Enable/disable automatic calibration of CO2 sensor", access: "ALL" }),
        binary(#{ name: "led_indication", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 515, type: 16 }, description: "Enable/disable LED indication", access: "ALL" }),
        numeric(#{ name: "co2_moderate_threshold", unit: "ppm", value_min: 0, value_max: 5000, value_step: 1, cluster: "msCO2", attribute: #{ id: 516, type: 33 }, description: "Threshold for moderate CO2 level", access: "ALL" }),
        numeric(#{ name: "co2_hazardous_threshold", unit: "ppm", value_min: 0, value_max: 5000, value_step: 1, cluster: "msCO2", attribute: #{ id: 517, type: 33 }, description: "Threshold for hazardous CO2 level", access: "ALL" }),
        numeric(#{ name: "formaldehyde_moderate_threshold", unit: "ppb", value_min: 0, value_max: 5000, value_step: 1, cluster: "msFormaldehyde", attribute: #{ id: 516, type: 33 }, description: "Threshold for moderate formaldehyde (CH2O) level", access: "ALL" }),
        numeric(#{ name: "formaldehyde_hazardous_threshold", unit: "ppb", value_min: 0, value_max: 5000, value_step: 1, cluster: "msFormaldehyde", attribute: #{ id: 517, type: 33 }, description: "Threshold for hazardous formaldehyde (CH2O) level", access: "ALL" }),
        numeric(#{ name: "temperature_offset", unit: "°C", value_min: -20, value_max: 20, value_step: 0.1, scale: 10, cluster: "msTemperatureMeasurement", attribute: #{ id: 528, type: 41 }, description: "Temperature calibration offset", access: "ALL" }),
        numeric(#{ name: "humidity_offset", unit: "%", value_min: -50, value_max: 50, value_step: 1, cluster: "msRelativeHumidity", attribute: #{ id: 528, type: 41 }, description: "Humidity calibration offset", access: "ALL" }),
        numeric(#{ name: "pressure_offset", unit: "hPa", value_min: -1000, value_max: 1000, value_step: 1, cluster: "msPressureMeasurement", attribute: #{ id: 528, type: 41 }, description: "Pressure calibration offset", access: "ALL" }),
        numeric(#{ name: "formaldehyde_offset", unit: "adc", value_min: -100, value_max: 100, value_step: 1, cluster: "msFormaldehyde", attribute: #{ id: 528, type: 40 }, description: "Formaldehyde ADC range calibration offset", access: "STATE_SET" }),
    ],
});
