// EFEKTA zFlora_X_Max — Plant watering sensor zFlora X Max with signal amplifier
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "zFlora_X_Max").

device(#{
    zigbee_model: ["zFlora_X_Max"],
    model: "zFlora_X_Max",
    vendor: "EFEKTA",
    description: "Plant watering sensor zFlora X Max with signal amplifier",

    extend: [
        identify(),
        numeric(#{ name: "soil_moisture", cluster: "msSoilMoisture", attribute: "measuredValue", reporting: false, description: "Measured soil moisture value", unit: "%", scale: 100, access: "STATE" }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: false, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        illuminance(#{ reporting: false, access: "STATE" }),
        numeric(#{ name: "lux_factor", value_min: 0.1, value_max: 10, value_step: 0.1, cluster: "msIlluminanceMeasurement", attribute: #{ id: 784, type: 57 }, description: "Lux factor", access: "STATE_SET" }),
        numeric(#{ name: "reading_interval", unit: "min", value_min: 1, value_max: 360, cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Setting the time in minutes, by default 9 minutes", access: "STATE_SET" }),
        binary(#{ name: "smart_sleep", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 534, type: 16 }, description: "Enable Smart Sleep, short wakeup every 7 seconds", access: "STATE_SET" }),
        enum_lookup(#{ name: "tx_radio_power", lookup: [["4dbm", 4], ["19dbm", 19]], cluster: "genPowerCfg", attribute: #{ id: 566, type: 40 }, description: "Set TX Radio Power, dbm", access: "STATE_SET" }),
        numeric(#{ name: "lower_level", unit: "%", value_min: 0, value_max: 99, cluster: "msSoilMoisture", attribute: #{ id: 1282, type: 33 }, description: "Lower level of soil moisture 0% is:", access: "STATE_SET" }),
        numeric(#{ name: "upper_level", unit: "%", value_min: 1, value_max: 100, cluster: "msSoilMoisture", attribute: #{ id: 1283, type: 33 }, description: "Upper level of soil moisture 100% is:", access: "STATE_SET" }),
        binary(#{ name: "temperature_compensation", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msTemperatureMeasurement", attribute: #{ id: 1284, type: 16 }, description: "Temperature compensation", access: "STATE_SET" }),
        battery(#{ percentage_reporting_config: false, low_status: false, voltage: false, voltage_reporting: false, voltage_reporting_config: false }),
    ],
});
