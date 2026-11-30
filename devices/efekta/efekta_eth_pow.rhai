// EFEKTA EFEKTA_eTH_POW — Temperature and humidity smart sensor with with e-ink display
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_eTH_POW").

device(#{
    zigbee_model: ["EFEKTA_eTH_POW_E_LR", "EFEKTA_eTH_POW_R_LR", "EFEKTA_eTH_POW_E", "EFEKTA_eTH_POW_E_WT", "EFEKTA_eTH_POW_E_LR_WT", "EFEKTA_eTH_POW_R_LR_WT"],
    model: "EFEKTA_eTH_POW",
    vendor: "EFEKTA",
    description: "Temperature and humidity smart sensor with with e-ink display",

    extend: [
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: false, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        numeric(#{ name: "humidity", cluster: "msRelativeHumidity", attribute: "measuredValue", reporting: false, description: "Measured relative humidity", unit: "%", scale: 100, access: "STATE" }),
        numeric(#{ name: "mains_voltage", unit: "V", cluster: "genPowerCfg", attribute: "mainsVoltage", description: "Mains voltage", scale: 10, precision: 1, access: "STATE" }),
        battery(#{ percentage: true, percentage_reporting: false, low_status: true, voltage: false, voltage_reporting: false }),
        numeric(#{ name: "reading_interval", unit: "sec", value_min: 10, value_max: 300, cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Setting the sensor reading interval in seconds, by default 40 seconds", access: "STATE_SET" }),
        binary(#{ name: "heater", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msTemperatureMeasurement", attribute: #{ id: 1317, type: 16 }, description: "Activation of the sensor heating service mode, 15 minutes", access: "STATE_SET" }),
        enum_lookup(#{ name: "tx_radio_power", lookup: [["4dbm", 4], ["19dbm", 19]], cluster: "genPowerCfg", attribute: #{ id: 566, type: 40 }, description: "Set TX Radio Power, dbm", access: "STATE_SET" }),
        binary(#{ name: "comparison_previous_data", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 517, type: 16 }, description: "Enable сontrol of comparison with previous data", access: "STATE_SET" }),
        enum_lookup(#{ name: "invert", lookup: [["BW", 0], ["WB", 1]], cluster: "genPowerCfg", attribute: #{ id: 61444, type: 32 }, description: "Invert display color", access: "STATE_SET" }),
        enum_lookup(#{ name: "fastmode", lookup: [["Fast", 0], ["Ultra Fast", 1]], cluster: "genPowerCfg", attribute: #{ id: 61445, type: 32 }, description: "Display refresh mode", access: "STATE_SET" }),
    ],
});
