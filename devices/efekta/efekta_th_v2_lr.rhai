// EFEKTA EFEKTA_TH_v2_LR — Temperature and humidity sensors with a signal amplifier. Simple Thermostat.
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_TH_v2_LR").

device(#{
    zigbee_model: ["EFEKTA_TH_v2_LR"],
    model: "EFEKTA_TH_v2_LR",
    vendor: "EFEKTA",
    description: "Temperature and humidity sensors with a signal amplifier. Simple Thermostat.",

    extend: [
        identify(),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        numeric(#{ name: "humidity", cluster: "msRelativeHumidity", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured relative humidity", unit: "%", scale: 100, access: "STATE" }),
        battery(#{ percentage: true, low_status: true, voltage: true, percentage_reporting: true, voltage_reporting: true, percentage_reporting_config: #{ min: 3600, max: 21600, change: 1 }, voltage_reporting_config: #{ min: 3600, max: 21600, change: 1 } }),
        numeric(#{ name: "reading_interval", unit: "sec", value_min: 10, value_max: 360, cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Setting the sensor reading interval in seconds, by default 30 seconds", access: "STATE_SET" }),
        enum_lookup(#{ name: "tx_radio_power", lookup: [["4dbm", 4], ["19dbm", 19]], cluster: "genPowerCfg", attribute: #{ id: 566, type: 40 }, description: "Set TX Radio Power, dbm", access: "STATE_SET" }),
        binary(#{ name: "smart_sleep", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 534, type: 16 }, description: "Enable Smart Sleep, short wakeup every 7 seconds", access: "STATE_SET" }),
        numeric(#{ name: "uptime", unit: "Hours", cluster: "genTime", attribute: "standardTime", description: "Uptime", scale: 3600, precision: 1, access: "STATE" }),
        binary(#{ name: "config_report_enable", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 629, type: 16 }, description: "Enable reporting based on reporting configuration", access: "STATE_SET" }),
        binary(#{ name: "comparison_previous_data", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 517, type: 16 }, description: "Enable сontrol of comparison with previous data", access: "STATE_SET" }),
        binary(#{ name: "enabling_temperature_control", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msTemperatureMeasurement", attribute: #{ id: 544, type: 16 }, description: "Enables/disables Tempearure control", access: "STATE_SET" }),
        enum_lookup(#{ name: "temperature_actions", lookup: [["HEAT", 0], ["COOL", 1]], cluster: "msTemperatureMeasurement", attribute: #{ id: 549, type: 16 }, description: "Heat or cool", access: "STATE_SET" }),
        numeric(#{ name: "high_temperature", unit: "°C", value_min: -40, value_max: 90, cluster: "msTemperatureMeasurement", attribute: #{ id: 545, type: 41 }, description: "Setting High Temperature Border", access: "STATE_SET" }),
        numeric(#{ name: "low_temperature", unit: "°C", value_min: -40, value_max: 90, cluster: "msTemperatureMeasurement", attribute: #{ id: 546, type: 41 }, description: "Setting Low Temperature Border", access: "STATE_SET" }),
        binary(#{ name: "enabling_humidity_control", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msRelativeHumidity", attribute: #{ id: 544, type: 16 }, description: "Enables/disables Humidity control", access: "STATE_SET" }),
        enum_lookup(#{ name: "humidity_actions", lookup: [["WET", 0], ["DRY", 1]], cluster: "msRelativeHumidity", attribute: #{ id: 549, type: 16 }, description: "Wet or dry", access: "STATE_SET" }),
        numeric(#{ name: "high_humidity", unit: "%", value_min: 0, value_max: 99, cluster: "msRelativeHumidity", attribute: #{ id: 545, type: 33 }, description: "Setting High Humidity Border", access: "STATE_SET" }),
        numeric(#{ name: "low_humidity", unit: "%", value_min: 0, value_max: 99, cluster: "msRelativeHumidity", attribute: #{ id: 546, type: 33 }, description: "Setting Low Humidity Border", access: "STATE_SET" }),
    ],
});
