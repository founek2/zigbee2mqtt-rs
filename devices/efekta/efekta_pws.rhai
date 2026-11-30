// EFEKTA EFEKTA_PWS — [Plant Watering Sensor, CR2450, CR2477 batteries, temperature ]
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_PWS").

device(#{
    zigbee_model: ["EFEKTA_PWS"],
    model: "EFEKTA_PWS",
    vendor: "EFEKTA",
    description: "[Plant Watering Sensor, CR2450, CR2477 batteries, temperature ]",

    extend: [
        numeric(#{ name: "soil_moisture", cluster: "msSoilMoisture", attribute: "measuredValue", reporting: #{ min: 0, max: 21600, change: 0 }, description: "Measured soil moisture value", unit: "%", scale: 100, access: "STATE_GET" }),
        battery(#{ voltage: true, voltage_reporting_config: #{ min: 0, max: 21600, change: 0 }, percentage_reporting_config: #{ min: 0, max: 21600, change: 0 } }),
        temperature(#{ reporting: #{ min: 0, max: 21600, change: 0 } }),
        numeric(#{ name: "report_delay", unit: "min", value_min: 1, value_max: 240, cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Adjust Report Delay. Setting the time in minutes, by default 15 minutes" }),
    ],
});
