// EFEKTA EFEKTA_PWS_Max — Plant watering sensor EFEKTA PWS max
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_PWS_Max").

device(#{
    zigbee_model: ["EFEKTA_PWS_Max"],
    model: "EFEKTA_PWS_Max",
    vendor: "EFEKTA",
    description: "Plant watering sensor EFEKTA PWS max",

    extend: [
        numeric(#{ name: "soil_moisture", cluster: "msSoilMoisture", attribute: "measuredValue", reporting: #{ min: 0, max: 21600, change: 0 }, description: "Measured soil moisture value", unit: "%", scale: 100, access: "STATE_GET" }),
        battery(#{ voltage: true, voltage_reporting_config: #{ min: 0, max: 21600, change: 0 }, percentage_reporting_config: #{ min: 0, max: 21600, change: 0 } }),
        illuminance(#{ reporting: #{ min: 0, max: 21600, change: 0 } }),
        temperature(#{ reporting: #{ min: 0, max: 21600, change: 0 } }),
        humidity(#{ reporting: #{ min: 0, max: 21600, change: 0 } }),
    ],
});
