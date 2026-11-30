// EFEKTA Egony_Flower — Soil moisture sensor Egony_Flower, mod DIYRuZ Flower
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "Egony_Flower").

device(#{
    zigbee_model: ["Egony_Flower"],
    model: "Egony_Flower",
    vendor: "EFEKTA",
    description: "Soil moisture sensor Egony_Flower, mod DIYRuZ Flower",

    extend: [
        identify(),
        numeric(#{ name: "soil_moisture", cluster: "msSoilMoisture", attribute: "measuredValue", reporting: #{ min: 120, max: 3600, change: 25 }, description: "Measured soil moisture value", unit: "%", scale: 100, access: "STATE" }),
        battery(#{ percentage: true, low_status: true, voltage: true, percentage_reporting: true, voltage_reporting: true, percentage_reporting_config: #{ min: 3600, max: 21600, change: 1 }, voltage_reporting_config: #{ min: 3600, max: 21600, change: 1 } }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 120, max: 3600, change: 25 }, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        illuminance(#{ reporting: #{ min: 120, max: 3600, change: 25 }, access: "STATE" }),
        numeric(#{ name: "reading_interval", unit: "min.", value_min: 1, value_max: 360, cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Setting the time in minutes, by default 3 minutes", access: "STATE_SET" }),
        binary(#{ name: "smart_sleep", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 534, type: 16 }, description: "Enable Smart Sleep, short wakeup every 7 seconds", access: "STATE_SET" }),
        enum_lookup(#{ name: "tx_radio_power", lookup: [["0dbm", 0], ["4dbm", 4]], cluster: "genPowerCfg", attribute: #{ id: 566, type: 40 }, description: "Set TX Radio Power, dbm", access: "STATE_SET" }),
        numeric(#{ name: "lifetime", unit: "Hours", cluster: "genTime", attribute: "standardTime", description: "Device lifetime in hours", access: "STATE" }),
        enum_lookup(#{ name: "resolution", lookup: [["9 bit", 9], ["10 bit", 10], ["11 bit", 11], ["12 bit", 12]], cluster: "msTemperatureMeasurement", attribute: #{ id: 1312, type: 32 }, description: "Set Bit resolution DS18B20", access: "STATE_SET" }),
        numeric(#{ name: "temperature_offset", unit: "°C", value_min: -50, value_max: 50, value_step: 0.1, scale: 10, cluster: "msTemperatureMeasurement", attribute: #{ id: 1040, type: 41 }, description: "Adjust temperature", access: "STATE_SET" }),
        binary(#{ name: "temperature_compensation", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msTemperatureMeasurement", attribute: #{ id: 1284, type: 16 }, description: "Temperature compensation", access: "STATE_SET" }),
    ],
});
