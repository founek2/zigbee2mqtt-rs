// EFEKTA EFEKTA_TDS_Monitor — TDS Monitor with DS18B20 temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_TDS_Monitor").

device(#{
    zigbee_model: ["EFEKTA_TDS_Monitor"],
    model: "EFEKTA_TDS_Monitor",
    vendor: "EFEKTA",
    description: "TDS Monitor with DS18B20 temperature sensor",

    extend: [
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 30, max: 1800, change: 10 }, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        numeric(#{ name: "tds", unit: "ppm", cluster: "genBasic", attribute: #{ id: 1365, type: 57 }, description: "Measured TDS value", access: "STATE", reporting: #{ min: 10, max: 600, change: 0.1 }, precision: 1 }),
        enum_lookup(#{ name: "tds_coefficient", lookup: [["500", 500], ["550", 550], ["640", 640], ["700", 700], ["1000", 1000]], cluster: "genBasic", attribute: #{ id: 1367, type: 33 }, description: "TDS coefficient", access: "STATE_SET" }),
        numeric(#{ name: "reading_interval", unit: "Seconds", value_min: 10, value_max: 360, cluster: "genBasic", attribute: #{ id: 513, type: 33 }, description: "Setting the sensor reading interval in seconds, by default 30 seconds", access: "STATE_SET" }),
        numeric(#{ name: "tds_offset", unit: "ppm", value_min: -100, value_max: 100, value_step: 0.1, cluster: "genBasic", attribute: #{ id: 1366, type: 57 }, description: "Adjust TDS", access: "STATE_SET" }),
        enum_lookup(#{ name: "tx_radio_power", lookup: [["4dbm", 4], ["19dbm", 19]], cluster: "genBasic", attribute: #{ id: 566, type: 40 }, description: "Set TX Radio Power, dbm", access: "STATE_SET" }),
    ],
});
