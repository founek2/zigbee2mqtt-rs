// EFEKTA EFEKTA_AQ_Smart_Monitor — EFEKTA CO2 & VOC Index Smart Monitor, rgb indicator, can control the relay, binding
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_AQ_Smart_Monitor").

device(#{
    zigbee_model: ["EFEKTA_AQ_Smart_Monitor"],
    model: "EFEKTA_AQ_Smart_Monitor",
    vendor: "EFEKTA",
    description: "EFEKTA CO2 & VOC Index Smart Monitor, rgb indicator, can control the relay, binding",

    extend: [
        identify(),
        numeric(#{ name: "co2", cluster: "msCO2", label: "CO2", attribute: "measuredValue", reporting: #{ min: 10, max: 600, change: 1e-06 }, description: "Measured value", unit: "ppm", scale: 1e-06, access: "STATE" }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        numeric(#{ name: "humidity", cluster: "msRelativeHumidity", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured relative humidity", unit: "%", scale: 100, access: "STATE" }),
        numeric(#{ name: "voc_index", unit: "VOC Index points", cluster: "genAnalogInput", attribute: "presentValue", description: "VOC index", access: "STATE", reporting: #{ min: 0, max: 300, change: 0 } }),
        numeric(#{ name: "reading_interval", unit: "seconds", value_min: 15, value_max: 300, cluster: "msCO2", attribute: #{ id: 513, type: 33 }, description: "Setting the sensor reading interval.", access: "STATE_SET" }),
        binary(#{ name: "light_indicator", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 529, type: 16 }, description: "Enable or Disable light indicator", access: "STATE_SET" }),
        numeric(#{ name: "light_indicator_level", unit: "%", value_min: 0, value_max: 100, cluster: "msCO2", attribute: #{ id: 521, type: 32 }, description: "Light indicator level", access: "STATE_SET" }),
        numeric(#{ name: "set_altitude", unit: "meters", value_min: 0, value_max: 3000, cluster: "msCO2", attribute: #{ id: 517, type: 33 }, description: "Setting the altitude above sea level (for high accuracy of the CO2 sensor)", access: "STATE_SET" }),
        numeric(#{ name: "temperature_offset", unit: "°C", value_min: -50, value_max: 50, value_step: 0.1, scale: 10, cluster: "msTemperatureMeasurement", attribute: #{ id: 1040, type: 41 }, description: "Adjust temperature", access: "STATE_SET" }),
        numeric(#{ name: "humidity_offset", unit: "%", value_min: -50, value_max: 50, value_step: 1, cluster: "msRelativeHumidity", attribute: #{ id: 528, type: 41 }, description: "Adjust humidity", access: "STATE_SET" }),
        binary(#{ name: "automatic_calibrations", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 1026, type: 16 }, description: "Automatic calibration of the CO2 sensor", access: "STATE_SET" }),
        binary(#{ name: "forced_recalibration", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 514, type: 16 }, description: "Start FRC (Perform Forced Recalibration of the CO2 Sensor)", access: "STATE_SET" }),
        binary(#{ name: "factory_reset_co2", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 518, type: 16 }, description: "Factory Reset CO2 sensor", access: "STATE_SET" }),
        numeric(#{ name: "manual_forced_recalibration", unit: "ppm", value_min: 0, value_max: 5000, cluster: "msCO2", attribute: #{ id: 519, type: 33 }, description: "Start Manual FRC (Perform Forced Recalibration of the CO2 Sensor)", access: "STATE_SET" }),
        binary(#{ name: "enable_co2_gas", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 544, type: 16 }, description: "Enable CO2 Gas Control", access: "STATE_SET" }),
        numeric(#{ name: "high_co2_gas", unit: "ppm", value_min: 400, value_max: 5000, cluster: "msCO2", attribute: #{ id: 545, type: 33 }, description: "Setting High CO2 Gas Border", access: "STATE_SET" }),
        numeric(#{ name: "low_co2_gas", unit: "ppm", value_min: 400, value_max: 5000, cluster: "msCO2", attribute: #{ id: 546, type: 33 }, description: "Setting Low CO2 Gas Border", access: "STATE_SET" }),
        binary(#{ name: "enable_voc", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genAnalogInput", attribute: #{ id: 544, type: 16 }, description: "Enable VOC Control", access: "STATE_SET" }),
        numeric(#{ name: "high_voc", unit: "VOC Index points", value_min: 0, value_max: 500, cluster: "genAnalogInput", attribute: #{ id: 545, type: 33 }, description: "Setting High VOC Border", access: "STATE_SET" }),
        numeric(#{ name: "low_voc", unit: "VOC Index points", value_min: 0, value_max: 500, cluster: "genAnalogInput", attribute: #{ id: 546, type: 33 }, description: "Setting Low VOC Border", access: "STATE_SET" }),
    ],
});
