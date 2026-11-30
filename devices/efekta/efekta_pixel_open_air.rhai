// EFEKTA EFEKTA_Pixel_Open_Air — CO2 Monitor with retro LCD Display, V1
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_Pixel_Open_Air").

device(#{
    zigbee_model: ["EFEKTA_Pixel_Open_Air"],
    model: "EFEKTA_Pixel_Open_Air",
    vendor: "EFEKTA",
    description: "CO2 Monitor with retro LCD Display, V1",

    extend: [
        identify(),
        numeric(#{ name: "co2", cluster: "msCO2", label: "CO2", attribute: "measuredValue", reporting: #{ min: 10, max: 600, change: 1e-06 }, description: "Measured value", unit: "ppm", scale: 1e-06, access: "STATE" }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        numeric(#{ name: "humidity", cluster: "msRelativeHumidity", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured relative humidity", unit: "%", scale: 100, access: "STATE" }),
        binary(#{ name: "backlight", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 529, type: 16 }, description: "Backlight of the Display", access: "STATE_SET" }),
        binary(#{ name: "night_onoff_backlight", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 1025, type: 16 }, description: "Enable Night Mode", access: "STATE_SET" }),
        numeric(#{ name: "night_on_backlight", unit: "Hr", value_min: 0, value_max: 23, cluster: "msCO2", attribute: #{ id: 1029, type: 32 }, description: "Night Mode activation time", access: "STATE_SET" }),
        numeric(#{ name: "night_off_backlight", unit: "Hr", value_min: 0, value_max: 23, cluster: "msCO2", attribute: #{ id: 1030, type: 32 }, description: "Night mode deactivation time", access: "STATE_SET" }),
        numeric(#{ name: "contrast", value_min: 0, value_max: 40, cluster: "msCO2", attribute: #{ id: 1093, type: 32 }, description: "Display Contrast", access: "STATE_SET" }),
        numeric(#{ name: "temperature_offset", unit: "°C", value_min: -50, value_max: 50, value_step: 0.1, scale: 10, cluster: "msTemperatureMeasurement", attribute: #{ id: 528, type: 41 }, description: "Adjust temperature", access: "STATE_SET" }),
        numeric(#{ name: "humidity_offset", unit: "%", value_min: -50, value_max: 50, value_step: 1, cluster: "msRelativeHumidity", attribute: #{ id: 528, type: 41 }, description: "Adjust humidity", access: "STATE_SET" }),
        binary(#{ name: "automatic_calibrations", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 1026, type: 16 }, description: "Automatic calibration of the CO2 sensor", access: "STATE_SET" }),
        binary(#{ name: "forced_recalibration_on_air", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 514, type: 16 }, description: "Forced Recalibration of the CO2 Sensor on fresh air", access: "STATE_SET" }),
        numeric(#{ name: "co2_error_read", cluster: "msCO2", attribute: #{ id: 1092, type: 33 }, description: "CO2 Error Read", access: "STATE" }),
        binary(#{ name: "enable_gas", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 544, type: 16 }, description: "Enable CO2 Gas Control", access: "STATE_SET" }),
        binary(#{ name: "invert_logic_gas", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 549, type: 16 }, description: "Enable invert logic CO2 Gas Control", access: "STATE_SET" }),
        numeric(#{ name: "high_gas", unit: "ppm", value_min: 400, value_max: 5000, cluster: "msCO2", attribute: #{ id: 545, type: 33 }, description: "Setting High CO2 Gas Border", access: "STATE_SET" }),
        numeric(#{ name: "low_gas", unit: "ppm", value_min: 400, value_max: 5000, cluster: "msCO2", attribute: #{ id: 546, type: 33 }, description: "Setting Low CO2 Gas Border", access: "STATE_SET" }),
    ],
});
