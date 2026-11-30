// EFEKTA EFEKTA_T8_POW — Temperature sensor with a signal amplifier, support up to 8 DS18B20
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_T8_POW").

device(#{
    zigbee_model: ["EFEKTA_T8_POW"],
    model: "EFEKTA_T8_POW",
    vendor: "EFEKTA",
    description: "Temperature sensor with a signal amplifier, support up to 8 DS18B20",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4], ["5", 5], ["6", 6], ["7", 7], ["8", 8]] }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured value of the 1 temperature sensor", unit: "°C", scale: 100, access: "STATE", endpoint_names: ["1"] }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured value of the 2 temperature sensor", unit: "°C", scale: 100, access: "STATE", endpoint_names: ["2"] }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured value of the 3 temperature sensor", unit: "°C", scale: 100, access: "STATE", endpoint_names: ["3"] }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured value of the 4 temperature sensor", unit: "°C", scale: 100, access: "STATE", endpoint_names: ["4"] }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured value of the 5 temperature sensor", unit: "°C", scale: 100, access: "STATE", endpoint_names: ["5"] }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured value of the 6 temperature sensor", unit: "°C", scale: 100, access: "STATE", endpoint_names: ["6"] }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured value of the 7 temperature sensor", unit: "°C", scale: 100, access: "STATE", endpoint_names: ["7"] }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured value of the 8 temperature sensor", unit: "°C", scale: 100, access: "STATE", endpoint_names: ["8"] }),
        battery(#{ percentage: true, low_status: true, voltage: false, percentage_reporting: true, percentage_reporting_config: #{ min: 3600, max: 21600, change: 1 } }),
        numeric(#{ name: "number_of_sensors", cluster: "msTemperatureMeasurement", attribute: #{ id: 41369, type: 32 }, description: "Number of ds18b20 sensors per data bus", access: "STATE" }),
        numeric(#{ name: "uptime", unit: "Hours", cluster: "genTime", attribute: "localTime", description: "Uptime", access: "STATE" }),
        numeric(#{ name: "mains_voltage", unit: "V", cluster: "genPowerCfg", attribute: "mainsVoltage", description: "Mains voltage", scale: 10, precision: 1, access: "STATE_GET" }),
        numeric(#{ name: "reading_interval", unit: "sec", value_min: 3, value_max: 360, cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Setting the sensor reading interval in seconds, by default 15 seconds", access: "STATE_SET" }),
        enum_lookup(#{ name: "tx_radio_power", lookup: [["4dbm", 4], ["19dbm", 19]], cluster: "genPowerCfg", attribute: #{ id: 566, type: 40 }, description: "Set TX Radio Power, dbm", access: "STATE_SET" }),
        enum_lookup(#{ name: "resolution", lookup: [["9 bit", 9], ["10 bit", 10], ["11 bit", 11], ["12 bit", 12]], cluster: "msTemperatureMeasurement", attribute: #{ id: 1312, type: 32 }, description: "Set Bit resolution DS18B20", access: "STATE_SET" }),
        binary(#{ name: "smart_sleep", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 534, type: 16 }, description: "Enable Smart Sleep, short wakeup every 2-7 seconds", access: "STATE_SET" }),
    ],
});
