// EFEKTA EFEKTA_eFlora_Max_Pro — Plant Watering Sensor with e-ink display 2.13 with signal amplifier
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_eFlora_Max_Pro").

device(#{
    zigbee_model: ["EFEKTA_eFlora_Max_Pro"],
    model: "EFEKTA_eFlora_Max_Pro",
    vendor: "EFEKTA",
    description: "Plant Watering Sensor with e-ink display 2.13 with signal amplifier",

    extend: [
        numeric(#{ name: "soil_moisture", cluster: "msSoilMoisture", attribute: "measuredValue", reporting: #{ min: 600, max: 7200, change: 100 }, description: "Measured soil moisture value", unit: "%", scale: 100, access: "STATE" }),
        numeric(#{ name: "vpd", unit: "kPa", cluster: "msSoilMoisture", attribute: #{ id: 832, type: 41 }, description: "Vapor Pressure Deficit (VPD) from built-in sensor", scale: 100, access: "STATE" }),
        battery(#{ percentage: true, low_status: true, voltage: true, percentage_reporting: true, voltage_reporting: true, percentage_reporting_config: #{ min: 3600, max: 21600, change: 1 }, voltage_reporting_config: #{ min: 3600, max: 21600, change: 1 } }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 120, max: 3600, change: 25 }, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        numeric(#{ name: "humidity", cluster: "msRelativeHumidity", attribute: "measuredValue", reporting: #{ min: 300, max: 3600, change: 50 }, description: "Measured relative humidity", unit: "%", scale: 100, access: "STATE" }),
        illuminance(#{ reporting: #{ min: 120, max: 3600, change: 25 }, access: "STATE" }),
        numeric(#{ name: "lux_factor", value_min: 1, value_max: 50, value_step: 1, cluster: "msIlluminanceMeasurement", attribute: #{ id: 784, type: 57 }, description: "Lux factor", access: "STATE_SET" }),
        numeric(#{ name: "reading_interval", unit: "min", value_min: 1, value_max: 360, cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Setting the time in minutes, by default 6 minutes", access: "STATE_SET" }),
        enum_lookup(#{ name: "tx_radio_power", lookup: [["4dbm", 4], ["19dbm", 19]], cluster: "genPowerCfg", attribute: #{ id: 566, type: 40 }, description: "Set TX Radio Power, dbm", access: "STATE_SET" }),
        enum_lookup(#{ name: "invert", lookup: [["BW", 0], ["WB", 1]], cluster: "genPowerCfg", attribute: #{ id: 61444, type: 32 }, description: "Invert display color", access: "STATE_SET" }),
        enum_lookup(#{ name: "fastmode", lookup: [["Fast", 0], ["Ultra Fast", 1]], cluster: "genPowerCfg", attribute: #{ id: 61445, type: 32 }, description: "Display refresh mode", access: "STATE_SET" }),
        numeric(#{ name: "lower_level", unit: "%", value_min: 0, value_max: 99, cluster: "msSoilMoisture", attribute: #{ id: 1282, type: 33 }, description: "Lower level of soil moisture 0% is:", access: "STATE_SET" }),
        numeric(#{ name: "upper_level", unit: "%", value_min: 1, value_max: 100, cluster: "msSoilMoisture", attribute: #{ id: 1283, type: 33 }, description: "Upper level of soil moisture 100% is:", access: "STATE_SET" }),
        binary(#{ name: "temperature_compensation", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msSoilMoisture", attribute: #{ id: 1285, type: 16 }, description: "Temperature compensation", access: "STATE_SET" }),
    ],
});
