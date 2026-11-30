// EFEKTA EFEKTA_TH_POW — Temperature and humidity smart monitor with voltage detector
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_TH_POW").

device(#{
    zigbee_model: ["EFEKTA_TH_POW_E", "EFEKTA_TH_POW_R"],
    model: "EFEKTA_TH_POW",
    vendor: "EFEKTA",
    description: "Temperature and humidity smart monitor with voltage detector",

    extend: [
        identify(),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 0, max: 300, change: 0 }, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        numeric(#{ name: "humidity", cluster: "msRelativeHumidity", attribute: "measuredValue", reporting: #{ min: 0, max: 300, change: 0 }, description: "Measured relative humidity", unit: "%", scale: 100, access: "STATE" }),
        numeric(#{ name: "mains_voltage", unit: "V", cluster: "genPowerCfg", attribute: "mainsVoltage", description: "Mains voltage", scale: 10, precision: 1, access: "STATE_GET" }),
        battery(#{ percentage: true, low_status: true, voltage: false, percentage_reporting: true, percentage_reporting_config: #{ min: 10, max: 600, change: 1 } }),
        numeric(#{ name: "lifetime", unit: "Hours", cluster: "genTime", attribute: "localTime", description: "Uptime", access: "STATE" }),
        numeric(#{ name: "dew_point", unit: "°C", cluster: "msTemperatureMeasurement", attribute: #{ id: 833, type: 41 }, description: "Dew point calculated from built-in sensor data", scale: 100, access: "STATE" }),
        numeric(#{ name: "air_enthalpy", unit: "kJ/kg", cluster: "msTemperatureMeasurement", attribute: #{ id: 835, type: 41 }, description: "Air enthalpy derived from built-in sensor", scale: 100, access: "STATE" }),
        numeric(#{ name: "vpd", unit: "kPa", cluster: "msTemperatureMeasurement", attribute: #{ id: 832, type: 41 }, description: "Vapor Pressure Deficit (VPD) from built-in sensor", scale: 100, access: "STATE" }),
        numeric(#{ name: "reading_interval", unit: "sec", value_min: 3, value_max: 300, cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Setting the sensor reading interval in seconds, by default 5 seconds", access: "STATE_SET" }),
        binary(#{ name: "heater", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msTemperatureMeasurement", attribute: #{ id: 1317, type: 16 }, description: "Activation of the sensor heating service mode, 15 minutes", access: "STATE_SET" }),
        enum_lookup(#{ name: "tx_radio_power", lookup: [["4dbm", 4], ["19dbm", 19]], cluster: "genPowerCfg", attribute: #{ id: 566, type: 32 }, description: "Set TX Radio Power, dbm", access: "STATE_SET" }),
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
