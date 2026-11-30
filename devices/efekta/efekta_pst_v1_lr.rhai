// EFEKTA EFEKTA_PST_V1_LR — Water, gas smart pressure monitor with signal amplifier
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_PST_V1_LR").

device(#{
    zigbee_model: ["EFEKTA_PST_V1_LR"],
    model: "EFEKTA_PST_V1_LR",
    vendor: "EFEKTA",
    description: "Water, gas smart pressure monitor with signal amplifier",

    extend: [
        numeric(#{ name: "pressure", cluster: "msPressureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 1 }, description: "Measured pressure value in kPa", unit: "kPa", scale: 10, access: "STATE" }),
        numeric(#{ name: "bar", unit: "bar", cluster: "msPressureMeasurement", attribute: "measuredValue", description: "Measured pressure value in bar", scale: 1000, precision: 2, access: "STATE" }),
        numeric(#{ name: "psi", unit: "psi", cluster: "msPressureMeasurement", attribute: "measuredValue", description: "Measured pressure value in psi", scale: 68.94757, precision: 2, access: "STATE" }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        numeric(#{ name: "pressure_offset", unit: "hPa", value_min: -100, value_max: 100, cluster: "msPressureMeasurement", attribute: #{ id: 528, type: 41 }, description: "Adjust first pressure sensor", access: "STATE_SET" }),
        numeric(#{ name: "raw_temperature_calibration", unit: "raw unit", value_min: -8192, value_max: 8192, cluster: "msTemperatureMeasurement", attribute: #{ id: 8, type: 41 }, description: "Adjust first temperature sensor", access: "STATE_SET" }),
        numeric(#{ name: "raw_temperature", unit: "raw unit", cluster: "msTemperatureMeasurement", attribute: #{ id: 7, type: 33 }, description: "Sensor raw temperature", access: "STATE" }),
        numeric(#{ name: "raw_temperature_recalibrated", unit: "raw unit", cluster: "msTemperatureMeasurement", attribute: #{ id: 9, type: 33 }, description: "Recalibrated sensor raw temperature", access: "STATE" }),
        enum_lookup(#{ name: "range", lookup: [["0-10 Bar", 10], ["0-16 Bar", 16]], cluster: "msPressureMeasurement", attribute: #{ id: 640, type: 32 }, description: "Measuring range of the sensor" }),
        battery(#{ percentage: true, low_status: true, voltage: true, percentage_reporting: true, voltage_reporting: false, percentage_reporting_config: #{ min: 3600, max: 21600, change: 1 } }),
        numeric(#{ name: "uptime", unit: "Hours", cluster: "genTime", attribute: "localTime", description: "Uptime", access: "STATE" }),
        numeric(#{ name: "reading_interval", unit: "sec", value_min: 10, value_max: 300, cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Setting the sensor reading interval in seconds, by default 15 seconds", access: "STATE_SET" }),
        enum_lookup(#{ name: "tx_radio_power", lookup: [["4dbm", 4], ["19dbm", 19]], cluster: "genPowerCfg", attribute: #{ id: 566, type: 40 }, description: "Set TX Radio Power, dbm", access: "STATE_SET" }),
        binary(#{ name: "smart_sleep", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 534, type: 16 }, description: "Enable Smart Sleep, short wakeup every 7 seconds", access: "STATE_SET" }),
        binary(#{ name: "config_report_enable", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 629, type: 16 }, description: "Enable reporting based on reporting configuration", access: "STATE_SET" }),
        binary(#{ name: "comparison_previous_data", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 517, type: 16 }, description: "Enable сontrol of comparison with previous data", access: "STATE_SET" }),
        enum_lookup(#{ name: "overheating", lookup: [["FALSE", 0], ["TRUE", 1]], cluster: "msPressureMeasurement", attribute: #{ id: 32, type: 16 }, description: "Sensor overheating detection", access: "STATE" }),
    ],
});
