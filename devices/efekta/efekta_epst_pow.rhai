// EFEKTA EFEKTA_ePST_POW — Water, gas smart pressure monitor with e-ink display
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_ePST_POW").

device(#{
    zigbee_model: ["EFEKTA_ePST_POW_E_LR", "EFEKTA_ePST_POW_R_LR"],
    model: "EFEKTA_ePST_POW",
    vendor: "EFEKTA",
    description: "Water, gas smart pressure monitor with e-ink display",

    extend: [
        numeric(#{ name: "pressure", cluster: "msPressureMeasurement", attribute: "measuredValue", reporting: false, description: "Pressure in kPa", unit: "kPa", scale: 10, access: "STATE" }),
        numeric(#{ name: "bar", unit: "bar", cluster: "msPressureMeasurement", attribute: "measuredValue", description: "Pressure in bar", scale: 1000, precision: 2, access: "STATE" }),
        numeric(#{ name: "psi", unit: "psi", cluster: "msPressureMeasurement", attribute: "measuredValue", description: "Pressure in psi", scale: 68.94757, precision: 2, access: "STATE" }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: false, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        numeric(#{ name: "pressure_offset", unit: "kPa", value_min: -100, value_max: 100, cluster: "msPressureMeasurement", attribute: #{ id: 528, type: 41 }, description: "Adjust pressure sensor", access: "STATE_SET" }),
        numeric(#{ name: "raw_temperature_calibration", unit: "raw unit", value_min: -8192, value_max: 8192, cluster: "msTemperatureMeasurement", attribute: #{ id: 8, type: 41 }, description: "Adjust temperature sensor", access: "STATE_SET" }),
        numeric(#{ name: "mains_voltage", unit: "V", cluster: "genPowerCfg", attribute: "mainsVoltage", description: "Mains voltage", scale: 10, precision: 1, access: "STATE" }),
        battery(#{ percentage: true, low_status: true, voltage: false, percentage_reporting: false, voltage_reporting: false }),
        numeric(#{ name: "reading_interval", unit: "sec", value_min: 10, value_max: 300, cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Setting the sensor reading interval in seconds, by default 20 seconds", access: "STATE_SET" }),
        enum_lookup(#{ name: "tx_radio_power", lookup: [["4dbm", 4], ["19dbm", 19]], cluster: "genPowerCfg", attribute: #{ id: 566, type: 40 }, description: "Set TX Radio Power, dbm", access: "STATE_SET" }),
        binary(#{ name: "comparison_previous_data", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 517, type: 16 }, description: "Enable сontrol of comparison with previous data", access: "STATE_SET" }),
        enum_lookup(#{ name: "invert", lookup: [["BW", 0], ["WB", 1]], cluster: "genPowerCfg", attribute: #{ id: 61444, type: 32 }, description: "Invert display color", access: "STATE_SET" }),
        enum_lookup(#{ name: "fastmode", lookup: [["Fast", 0], ["Ultra Fast", 1]], cluster: "genPowerCfg", attribute: #{ id: 61445, type: 32 }, description: "Display refresh mode", access: "STATE_SET" }),
    ],
});
