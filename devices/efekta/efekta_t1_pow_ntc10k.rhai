// EFEKTA EFEKTA_T1_POW_NTC10K — Temperature smart monitor with NTC sensor
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_T1_POW_NTC10K").

device(#{
    zigbee_model: ["EFEKTA_T1_POW_NTC10K"],
    model: "EFEKTA_T1_POW_NTC10K",
    vendor: "EFEKTA",
    description: "Temperature smart monitor with NTC sensor",

    extend: [
        identify(),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        numeric(#{ name: "mains_voltage", unit: "V", cluster: "genPowerCfg", attribute: "mainsVoltage", description: "Mains voltage", scale: 10, precision: 1, access: "STATE_GET" }),
        battery(#{ percentage: true, low_status: true, voltage: false, percentage_reporting: true, percentage_reporting_config: #{ min: 10, max: 600, change: 1 } }),
        numeric(#{ name: "lifetime", unit: "Hours", cluster: "genTime", attribute: "localTime", description: "Uptime", access: "STATE" }),
        numeric(#{ name: "reading_interval", unit: "sec", value_min: 3, value_max: 300, cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Setting the sensor reading interval in seconds, by default 15 seconds", access: "STATE_SET" }),
        enum_lookup(#{ name: "tx_radio_power", lookup: [["4dbm", 4], ["19dbm", 19]], cluster: "genPowerCfg", attribute: #{ id: 566, type: 40 }, description: "Set TX Radio Power, dbm", access: "STATE_SET" }),
        binary(#{ name: "smart_sleep", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 534, type: 16 }, description: "Enable Smart Sleep, short wakeup every 7 seconds", access: "STATE_SET" }),
        binary(#{ name: "config_report_enable", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 629, type: 16 }, description: "Enable reporting based on reporting configuration", access: "STATE_SET" }),
        binary(#{ name: "comparison_previous_data", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 517, type: 16 }, description: "Enable сontrol of comparison with previous data", access: "STATE_SET" }),
        enum_lookup(#{ name: "ntc status", lookup: [["NTC_OK", 0], ["OPEN_CIRCUIT", 1], ["SHORT_CIRCUIT", 2]], cluster: "msTemperatureMeasurement", attribute: #{ id: 402, type: 32 }, description: "NTC Status", access: "STATE" }),
        numeric(#{ name: "b_coefficient", value_min: 2000, value_max: 5000, value_step: 1, cluster: "msTemperatureMeasurement", attribute: #{ id: 404, type: 57 }, description: "Setting beta coefficient ", precision: 0, access: "STATE_SET" }),
        binary(#{ name: "enabling_temperature_control", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msTemperatureMeasurement", attribute: #{ id: 544, type: 16 }, description: "Enables/disables Tempearure control", access: "STATE_SET" }),
        enum_lookup(#{ name: "temperature_actions", lookup: [["HEAT", 0], ["COOL", 1]], cluster: "msTemperatureMeasurement", attribute: #{ id: 549, type: 16 }, description: "Heat or cool", access: "STATE_SET" }),
        numeric(#{ name: "high_temperature", unit: "°C", value_min: -40, value_max: 90, cluster: "msTemperatureMeasurement", attribute: #{ id: 545, type: 41 }, description: "Setting High Temperature Border", access: "STATE_SET" }),
        numeric(#{ name: "low_temperature", unit: "°C", value_min: -40, value_max: 90, cluster: "msTemperatureMeasurement", attribute: #{ id: 546, type: 41 }, description: "Setting Low Temperature Border", access: "STATE_SET" }),
    ],
});
