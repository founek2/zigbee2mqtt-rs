// EFEKTA EFEKTA_miniPWS — Mini plant watering sensor
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_miniPWS").

device(#{
    zigbee_model: ["EFEKTA_miniPWS"],
    model: "EFEKTA_miniPWS",
    vendor: "EFEKTA",
    description: "Mini plant watering sensor",

    extend: [
        numeric(#{ name: "soil_moisture", cluster: "msSoilMoisture", attribute: "measuredValue", reporting: #{ min: 0, max: 21600, change: 0 }, description: "Measured soil moisture value", unit: "%", scale: 100, access: "STATE_GET" }),
        battery(#{ voltage: true, voltage_reporting_config: #{ min: 0, max: 21600, change: 0 }, percentage_reporting_config: #{ min: 0, max: 21600, change: 0 } }),
        numeric(#{ name: "report_delay", unit: "min", value_min: 1, value_max: 180, cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Adjust Report Delay, by default 60 minutes" }),
    ],
});
