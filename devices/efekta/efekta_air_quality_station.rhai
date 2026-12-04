// EFEKTA EFEKTA_Air_Quality_Station — Air quality station
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_Air_Quality_Station").

device(#{
    zigbee_model: ["EFEKTA_Air_Quality_Station"],
    model: "EFEKTA_Air_Quality_Station",
    vendor: "EFEKTA",
    description: "Air quality station",

    extend: [
        numeric(#{ name: "co2", cluster: "msCO2", label: "CO2", attribute: "measuredValue", reporting: false, description: "Measured value", unit: "ppm", scale: 1e-06, access: "STATE" }),
        numeric(#{ name: "pm1", unit: "µg/m³", cluster: "pm25Measurement", attribute: #{ id: 1537, type: 57 }, description: "Measured PM1.0 (particulate matter) concentration", access: "STATE", reporting: false, precision: 1 }),
        numeric(#{ name: "pm25", cluster: "pm25Measurement", attribute: "measuredValue", reporting: false, description: "Measured PM2.5 (particulate matter) concentration", unit: "µg/m³", access: "STATE", precision: 1 }),
        numeric(#{ name: "pm4", unit: "µg/m³", cluster: "pm25Measurement", attribute: #{ id: 1541, type: 57 }, description: "Measured PM4.0 (particulate matter) concentration", access: "STATE", reporting: false, precision: 1 }),
        numeric(#{ name: "pm10", unit: "µg/m³", cluster: "pm25Measurement", attribute: #{ id: 1538, type: 57 }, description: "Measured PM10.0 (particulate matter) concentration", access: "STATE", reporting: false, precision: 1 }),
        numeric(#{ name: "pm_size", unit: "µm", cluster: "pm25Measurement", attribute: #{ id: 1539, type: 57 }, description: "Typical Particle Size", access: "STATE", reporting: false, precision: 2 }),
        numeric(#{ name: "aqi_25_index", unit: "PM2.5 Index", cluster: "pm25Measurement", attribute: #{ id: 1540, type: 57 }, description: "PM 2.5 INDEX", access: "STATE", reporting: false }),
        numeric(#{ name: "voc_index", unit: "VOC Index points", cluster: "genAnalogInput", attribute: "presentValue", description: "VOC index", access: "STATE", reporting: false }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: false, description: "Measured value of the built-in temperature sensor", unit: "°C", scale: 100, access: "STATE" }),
        numeric(#{ name: "humidity", cluster: "msRelativeHumidity", attribute: "measuredValue", reporting: false, description: "Measured value of the built-in humidity sensor", unit: "%", scale: 100, access: "STATE" }),
        illuminance(#{ access: "STATE", reporting: false }),
        numeric(#{ name: "report_delay", unit: "sec", value_min: 6, value_max: 600, cluster: "pm25Measurement", attribute: #{ id: 513, type: 33 }, description: "Setting the sensor report delay. Setting the time in seconds (6-600), by default 15 seconds", access: "STATE_SET" }),
        binary(#{ name: "auto_brightness", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msIlluminanceMeasurement", attribute: #{ id: 515, type: 16 }, description: "Enable or Disable Auto Brightness of the Display", access: "STATE_SET" }),
        binary(#{ name: "night_onoff_backlight", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msIlluminanceMeasurement", attribute: #{ id: 1025, type: 16 }, description: "Complete shutdown of the backlight at night mode", access: "STATE_SET" }),
        numeric(#{ name: "night_on_backlight", unit: "Hr", value_min: 0, value_max: 23, cluster: "msIlluminanceMeasurement", attribute: #{ id: 1029, type: 32 }, description: "Night mode activation time", access: "STATE_SET" }),
        numeric(#{ name: "night_off_backlight", unit: "Hr", value_min: 0, value_max: 23, cluster: "msIlluminanceMeasurement", attribute: #{ id: 1030, type: 32 }, description: "Night mode activation time", access: "STATE_SET" }),
        numeric(#{ name: "temperature_offset", unit: "°C", value_min: -50, value_max: 50, value_step: 0.1, scale: 10, cluster: "msTemperatureMeasurement", attribute: #{ id: 528, type: 41 }, description: "Adjust temperature", access: "STATE_SET" }),
        numeric(#{ name: "humidity_offset", unit: "%", value_min: -50, value_max: 50, value_step: 1, cluster: "msRelativeHumidity", attribute: #{ id: 528, type: 41 }, description: "Adjust humidity", access: "STATE_SET" }),
        numeric(#{ name: "auto_clean_interval", unit: "day", value_min: 0, value_max: 10, value_step: 1, cluster: "pm25Measurement", attribute: #{ id: 816, type: 32 }, description: "Auto clean interval PM2.5 sensor", access: "STATE_SET" }),
        binary(#{ name: "manual_clean", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "pm25Measurement", attribute: #{ id: 817, type: 16 }, description: "Manual clean PM2.5 sensor", access: "STATE_SET" }),
        numeric(#{ name: "set_altitude", unit: "meters", value_min: 0, value_max: 3000, cluster: "msCO2", attribute: #{ id: 517, type: 33 }, description: "Setting the altitude above sea level (for high accuracy of the CO2 sensor)", access: "STATE_SET" }),
        binary(#{ name: "forced_recalibration", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 514, type: 16 }, description: "Start FRC (Perform Forced Recalibration of the CO2 Sensor)", access: "STATE_SET" }),
        numeric(#{ name: "manual_forced_recalibration", unit: "ppm", value_min: 0, value_max: 5000, cluster: "msCO2", attribute: #{ id: 519, type: 33 }, description: "Start Manual FRC (Perform Forced Recalibration of the CO2 Sensor)", access: "STATE_SET" }),
        binary(#{ name: "automatic_self_calibration", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 1026, type: 16 }, description: "Automatic self calibration", access: "STATE_SET" }),
        binary(#{ name: "factory_reset_co2", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 518, type: 16 }, description: "Factory Reset CO2 sensor", access: "STATE_SET" }),
    ],
});
