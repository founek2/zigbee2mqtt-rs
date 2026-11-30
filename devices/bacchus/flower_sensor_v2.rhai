// Bacchus Flower_Sensor_v2 — Flower soil moisture sensor
// Port of the zigbee-herdsman-converters definition (src/devices/bacchus.ts, "Flower_Sensor_v2").

device(#{
    zigbee_model: ["Flower_Sensor_v2"],
    model: "Flower_Sensor_v2",
    vendor: "Bacchus",
    description: "Flower soil moisture sensor",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1]] }),
        numeric(#{ name: "soil_moisture", cluster: "msSoilMoisture", attribute: "measuredValue", reporting: #{ min: 0, max: 3600, change: 0 }, description: "Measured soil moisture value", unit: "%", scale: 100, access: "STATE" }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 0, max: 3600, change: 0 }, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        illuminance(#{ access: "STATE", reporting: #{ min: 0, max: 3600, change: 0 } }),
        numeric(#{ name: "report_delay", unit: "min", value_min: 1, value_max: 600, cluster: "msSoilMoisture", attribute: #{ id: 515, type: 33 }, description: "Reporting interval", access: "STATE_SET" }),
        numeric(#{ name: "threshold", unit: "%", value_min: 0, value_max: 100, cluster: "msSoilMoisture", attribute: #{ id: 514, type: 33 }, description: "Reporting interval", access: "STATE_SET" }),
        battery(#{ voltage: true, voltage_reporting_config: #{ min: 0, max: 3600, change: 0 }, percentage_reporting_config: #{ min: 0, max: 3600, change: 0 } }),
    ],

    configure: [
        zcl::read("msSoilMoisture", [0x0202, 0x0203], #{ endpoint: 1 }),
    ],
});
