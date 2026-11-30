// EFEKTA EFEKTA_iAQ_S_III — Air Quality Monitor, CO2, VOC, outdoor temperature and humidity, date and time
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_iAQ_S_III").

device(#{
    zigbee_model: ["EFEKTA_iAQ_S_III"],
    model: "EFEKTA_iAQ_S_III",
    vendor: "EFEKTA",
    description: "Air Quality Monitor, CO2, VOC, outdoor temperature and humidity, date and time",

    extend: [
        numeric(#{ name: "co2", cluster: "msCO2", label: "CO2", attribute: "measuredValue", reporting: #{ min: 10, max: 600, change: 1e-06 }, description: "Measured value", unit: "ppm", scale: 1e-06, access: "STATE" }),
        numeric(#{ name: "voc_index", unit: "VOC Index points", cluster: "genAnalogInput", attribute: "presentValue", description: "VOC index", reporting: #{ min: 10, max: 600, change: 1 }, access: "STATE" }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        numeric(#{ name: "humidity", cluster: "msRelativeHumidity", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured relative humidity", unit: "%", scale: 100, access: "STATE" }),
        illuminance(#{ reporting: #{ min: 30, max: 1800, change: 10 }, access: "STATE" }),
        binary(#{ name: "auto_brightness", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msIlluminanceMeasurement", attribute: #{ id: 515, type: 16 }, description: "Enable or Disable Auto Brightness of the Display", access: "STATE_SET" }),
        binary(#{ name: "night_onoff_backlight", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msIlluminanceMeasurement", attribute: #{ id: 1025, type: 16 }, description: "Complete shutdown of the backlight at night mode", access: "STATE_SET" }),
        numeric(#{ name: "night_on_backlight", unit: "Hr", value_min: 0, value_max: 23, cluster: "msIlluminanceMeasurement", attribute: #{ id: 1029, type: 32 }, description: "Night mode activation time", access: "STATE_SET" }),
        numeric(#{ name: "night_off_backlight", unit: "Hr", value_min: 0, value_max: 23, cluster: "msIlluminanceMeasurement", attribute: #{ id: 1030, type: 32 }, description: "Night mode deactivation time", access: "STATE_SET" }),
        enum_lookup(#{ name: "long_chart_period", lookup: [["1H", 0], ["24H", 1]], cluster: "msCO2", attribute: #{ id: 516, type: 16 }, description: "The period of plotting the CO2 level(OFF - 1H | ON - 24H)", access: "STATE_SET" }),
        enum_lookup(#{ name: "long_chart_period2", lookup: [["1H", 0], ["24H", 1]], cluster: "msCO2", attribute: #{ id: 580, type: 16 }, description: "The period of plotting the VOC Index points(OFF - 1H | ON - 24H)", access: "STATE_SET" }),
        enum_lookup(#{ name: "internal_or_external", lookup: [["INTERNAL", 0], ["EXTERNAL", 1]], cluster: "msCO2", attribute: #{ id: 648, type: 16 }, description: "Display data from internal or external TH sensor", access: "STATE_SET" }),
        numeric(#{ name: "temperature_offset", unit: "°C", value_min: -50, value_max: 50, value_step: 0.1, scale: 10, cluster: "msTemperatureMeasurement", attribute: #{ id: 528, type: 41 }, description: "Adjust temperature", access: "STATE_SET" }),
        numeric(#{ name: "humidity_offset", unit: "%", value_min: -50, value_max: 50, value_step: 1, cluster: "msRelativeHumidity", attribute: #{ id: 528, type: 41 }, description: "Adjust humidity", access: "STATE_SET" }),
        numeric(#{ name: "set_altitude", unit: "meters", value_min: 0, value_max: 3000, cluster: "msCO2", attribute: #{ id: 517, type: 33 }, description: "Setting the altitude above sea level (for high accuracy of the CO2 sensor)", access: "STATE_SET" }),
        binary(#{ name: "automatic_scal", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 1026, type: 16 }, description: "Automatic self calibration", access: "STATE_SET" }),
        binary(#{ name: "forced_recalibration", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 514, type: 16 }, description: "Start FRC (Perform Forced Recalibration of the CO2 Sensor)", access: "STATE_SET" }),
        binary(#{ name: "factory_reset_co2", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 518, type: 16 }, description: "Factory Reset CO2 sensor", access: "STATE_SET" }),
        numeric(#{ name: "manual_forced_recalibration", unit: "ppm", value_min: 0, value_max: 5000, cluster: "msCO2", attribute: #{ id: 519, type: 33 }, description: "Start Manual FRC (Perform Forced Recalibration of the CO2 Sensor)", access: "STATE_SET" }),
        binary(#{ name: "enable_co2", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 544, type: 16 }, description: "Enable CO2 Gas Control", access: "STATE_SET" }),
        binary(#{ name: "invert_logic_co2", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 549, type: 16 }, description: "Enable invert logic CO2 Gas Control", access: "STATE_SET" }),
        numeric(#{ name: "high_co2", unit: "ppm", value_min: 400, value_max: 5000, cluster: "msCO2", attribute: #{ id: 545, type: 33 }, description: "Setting High CO2 Gas Border", access: "STATE_SET" }),
        numeric(#{ name: "low_co2", unit: "ppm", value_min: 400, value_max: 5000, cluster: "msCO2", attribute: #{ id: 546, type: 33 }, description: "Setting Low CO2 Gas Border", access: "STATE_SET" }),
        binary(#{ name: "enable_voc", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genAnalogInput", attribute: #{ id: 544, type: 16 }, description: "Enable CO2 Gas Control", access: "STATE_SET" }),
        binary(#{ name: "invert_logic_voc", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genAnalogInput", attribute: #{ id: 549, type: 16 }, description: "Enable invert logic CO2 Gas Control", access: "STATE_SET" }),
        numeric(#{ name: "high_voc", unit: "ppm", value_min: 0, value_max: 500, cluster: "genAnalogInput", attribute: #{ id: 545, type: 33 }, description: "Setting High CO2 Gas Border", access: "STATE_SET" }),
        numeric(#{ name: "low_voc", unit: "ppm", value_min: 0, value_max: 500, cluster: "genAnalogInput", attribute: #{ id: 546, type: 33 }, description: "Setting Low CO2 Gas Border", access: "STATE_SET" }),
    ],
});
