// Bacchus Flower_Sensor_v4 — Flower soil moisture sensor
// Port of the zigbee-herdsman-converters definition (src/devices/bacchus.ts, "Flower_Sensor_v4").

device(#{
    zigbee_model: ["Flower_Sensor_v4"],
    model: "Flower_Sensor_v4",
    vendor: "Bacchus",
    description: "Flower soil moisture sensor",

    extend: [
        numeric(#{ name: "soil_moisture", cluster: "msSoilMoisture", attribute: "measuredValue", reporting: #{ min: 0, max: 3600, change: 0 }, description: "Measured soil moisture value", unit: "%", scale: 100, access: "STATE" }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 0, max: 3600, change: 0 }, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        illuminance(#{ access: "STATE", reporting: #{ min: 0, max: 3600, change: 0 } }),
        numeric(#{ name: "report_delay", unit: "min", value_min: 1, value_max: 600, cluster: "msSoilMoisture", attribute: #{ id: 515, type: 33 }, description: "Reporting interval", access: "ALL" }),
        numeric(#{ name: "threshold", unit: "%", value_min: 0, value_max: 100, cluster: "msSoilMoisture", attribute: #{ id: 514, type: 33 }, description: "Reporting interval", access: "ALL" }),
        enum_lookup(#{ name: "tx_radio_power", lookup: [["10dbm", 10], ["19dbm", 19]], cluster: "genPowerCfg", attribute: #{ id: 516, type: 40 }, description: "Set TX Radio Power, dbm", access: "STATE_SET" }),
        binary(#{ name: "smart_sleep", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genPowerCfg", attribute: #{ id: 517, type: 16 }, description: "Enable Smart Sleep, short wakeup every 6 seconds", access: "STATE_SET" }),
        binary(#{ name: "thermal_compensation", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msSoilMoisture", attribute: #{ id: 518, type: 16 }, description: "Thermal compensation", access: "STATE_SET" }),
        battery(#{ voltage: true, voltage_reporting_config: #{ min: 0, max: 3600, change: 0 }, percentage_reporting_config: #{ min: 0, max: 3600, change: 0 } }),
    ],

    configure: [
        zcl::read("msSoilMoisture", [0x0202, 0x0203, 0x0206], #{ endpoint: 1 }),
        zcl::read("genPowerCfg", [0x0204, 0x0205], #{ endpoint: 1 }),
    ],
});
