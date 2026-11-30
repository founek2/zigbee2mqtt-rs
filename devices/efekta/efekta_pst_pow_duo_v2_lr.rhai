// EFEKTA EFEKTA_PST_POW_DUO_V2_LR — Water, gas smart pressure monitor with two sensors, power supply, V2
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_PST_POW_DUO_V2_LR").

device(#{
    zigbee_model: ["EFEKTA_PST_POW_DUO_V2_LR"],
    model: "EFEKTA_PST_POW_DUO_V2_LR",
    vendor: "EFEKTA",
    description: "Water, gas smart pressure monitor with two sensors, power supply, V2",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        numeric(#{ name: "pressure", cluster: "msPressureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 1 }, description: "Measured pressure value оf the first sensor in kPa", unit: "kPa", scale: 10, access: "STATE", endpoint_names: ["1"] }),
        numeric(#{ endpoint_names: ["1"], name: "bar", unit: "bar", cluster: "msPressureMeasurement", attribute: "measuredValue", description: "Measured pressure value оf the first sensor in bar", scale: 1000, precision: 2, access: "STATE" }),
        numeric(#{ endpoint_names: ["1"], name: "psi", unit: "psi", cluster: "msPressureMeasurement", attribute: "measuredValue", description: "Measured pressure value оf the first sensor in psi", scale: 68.94757, precision: 2, access: "STATE" }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured value of the first temperature sensor", unit: "°C", scale: 100, access: "STATE", endpoint_names: ["1"] }),
        numeric(#{ endpoint_names: ["1"], name: "pressure_offset", unit: "hPa", value_min: -1000, value_max: 1000, cluster: "msPressureMeasurement", attribute: #{ id: 528, type: 41 }, description: "Adjust first pressure sensor", access: "STATE_SET" }),
        numeric(#{ endpoint_names: ["1"], name: "temperature_offset", unit: "°C", value_min: -25, value_max: 25, value_step: 0.1, scale: 10, cluster: "msTemperatureMeasurement", attribute: #{ id: 528, type: 41 }, description: "Adjust temperature sensor", access: "STATE_SET" }),
        numeric(#{ name: "pressure", cluster: "msPressureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 1 }, description: "Measured pressure value оf the second sensor in kPa", unit: "kPa", scale: 10, access: "STATE", endpoint_names: ["2"] }),
        numeric(#{ endpoint_names: ["2"], name: "bar", unit: "bar", cluster: "msPressureMeasurement", attribute: "measuredValue", description: "Measured pressure value оf the second sensor in bar", scale: 1000, precision: 2, access: "STATE" }),
        numeric(#{ endpoint_names: ["2"], name: "psi", unit: "psi", cluster: "msPressureMeasurement", attribute: "measuredValue", description: "Measured pressure value оf the second sensor in psi", scale: 68.94757, precision: 2, access: "STATE" }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured value of the second temperature sensor", unit: "°C", scale: 100, access: "STATE", endpoint_names: ["2"] }),
        numeric(#{ endpoint_names: ["2"], name: "pressure_offset", unit: "hPa", value_min: -1000, value_max: 1000, cluster: "msPressureMeasurement", attribute: #{ id: 528, type: 41 }, description: "Adjust second pressure sensor", access: "STATE_SET" }),
        numeric(#{ endpoint_names: ["2"], name: "temperature_offset", unit: "°C", value_min: -25, value_max: 25, value_step: 0.1, scale: 10, cluster: "msTemperatureMeasurement", attribute: #{ id: 528, type: 41 }, description: "Adjust temperature sensor", access: "STATE_SET" }),
        numeric(#{ name: "mains_voltage", unit: "V", cluster: "genPowerCfg", attribute: "mainsVoltage", description: "Mains voltage", scale: 10, precision: 1, access: "STATE_GET" }),
        battery(#{ percentage: true, low_status: true, voltage: false, percentage_reporting: true, percentage_reporting_config: #{ min: 3600, max: 21600, change: 1 } }),
        numeric(#{ name: "uptime", unit: "Hours", cluster: "genTime", attribute: "localTime", description: "Uptime", access: "STATE" }),
        numeric(#{ name: "reading_interval", unit: "sec", value_min: 5, value_max: 360, cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Setting the sensor reading interval in seconds, by default 10 seconds", access: "STATE_SET" }),
        enum_lookup(#{ name: "sensor_type", lookup: [["0-1bar", 1], ["0-5bar", 5], ["0-6bar", 6], ["0-8bar", 8], ["0-10bar", 10], ["0-12bar", 12]], cluster: "genPowerCfg", attribute: #{ id: 640, type: 32 }, description: "Set sensor type", access: "STATE_SET" }),
        enum_lookup(#{ name: "tx_radio_power", lookup: [["4dbm", 4], ["19dbm", 19]], cluster: "genPowerCfg", attribute: #{ id: 566, type: 40 }, description: "Set TX Radio Power, dbm", access: "STATE_SET" }),
        binary(#{ name: "smart_sleep", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 534, type: 16 }, description: "Enable Smart Sleep, short wakeup every 2-7 seconds", access: "STATE_SET" }),
        binary(#{ name: "config_report_enable", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 629, type: 16 }, description: "Enable reporting based on reporting configuration", access: "STATE_SET" }),
        binary(#{ name: "comparison_previous_data", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 517, type: 16 }, description: "Enable сontrol of comparison with previous data", access: "STATE_SET" }),
    ],
});
