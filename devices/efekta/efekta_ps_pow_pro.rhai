// EFEKTA EFEKTA_PS_POW_PRO — Gas, water smart pressure monitor, high-precision and high-stability.
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_PS_POW_PRO").

device(#{
    zigbee_model: ["EFEKTA_PS_POW_PRO_LR", "EFEKTA_PS_POW_PRO"],
    model: "EFEKTA_PS_POW_PRO",
    vendor: "EFEKTA",
    description: "Gas, water smart pressure monitor, high-precision and high-stability.",

    extend: [
        numeric(#{ name: "pressure", cluster: "msPressureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 1 }, description: "Measured pressure value in kPa", unit: "kPa", scale: 10, access: "STATE", precision: 2 }),
        numeric(#{ unit: "bar", name: "Bar", description: "Measured pressure value in bar", cluster: "msPressureMeasurement", attribute: #{ id: 917, type: 57 }, access: "STATE", precision: 5, reporting: #{ min: 5, max: 1800, change: 0.001 } }),
        numeric(#{ name: "pressure_offset", unit: "hPa", value_min: -1000, value_max: 1000, cluster: "msPressureMeasurement", attribute: #{ id: 528, type: 41 }, description: "Adjust pressure sensor in hPa", access: "STATE_SET" }),
        numeric(#{ name: "mains_voltage", unit: "V", cluster: "genPowerCfg", attribute: "mainsVoltage", description: "Mains voltage", scale: 10, precision: 1, access: "STATE_GET" }),
        battery(#{ percentage: true, low_status: true, voltage: false, percentage_reporting: true, percentage_reporting_config: #{ min: 3600, max: 21600, change: 1 } }),
        numeric(#{ name: "uptime", unit: "Hours", cluster: "genTime", attribute: "localTime", description: "Uptime", access: "STATE" }),
        numeric(#{ name: "reading_interval", unit: "sec", value_min: 10, value_max: 360, cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Setting the sensor reading interval in seconds, by default 10 seconds", access: "STATE_SET" }),
        enum_lookup(#{ name: "tx_radio_power", lookup: [["4dbm", 4], ["19dbm", 19]], cluster: "genPowerCfg", attribute: #{ id: 566, type: 40 }, description: "Set TX Radio Power, dbm", access: "STATE_SET" }),
        binary(#{ name: "smart_sleep", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 534, type: 16 }, description: "Enable Smart Sleep, short wakeup every 2-7 seconds", access: "STATE_SET" }),
        binary(#{ name: "config_report_enable", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 629, type: 16 }, description: "Enable reporting based on reporting configuration", access: "STATE_SET" }),
        binary(#{ name: "comparison_previous_data", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 517, type: 16 }, description: "Enable сontrol of comparison with previous data", access: "STATE_SET" }),
    ],
});
