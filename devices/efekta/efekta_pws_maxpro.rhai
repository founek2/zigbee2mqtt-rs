// EFEKTA EFEKTA_PWS_MaxPro — Plant watering sensor EFEKTA PWS Max Pro,  long battery life
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_PWS_MaxPro").

device(#{
    zigbee_model: ["EFEKTA_PWS_MaxPro"],
    model: "EFEKTA_PWS_MaxPro",
    vendor: "EFEKTA",
    description: "Plant watering sensor EFEKTA PWS Max Pro,  long battery life",

    extend: [
        numeric(#{ name: "soil_moisture", cluster: "msSoilMoisture", attribute: "measuredValue", reporting: #{ min: 0, max: 21600, change: 0 }, description: "Measured soil moisture value", unit: "%", scale: 100, access: "STATE_GET" }),
        battery(#{ voltage: true, voltage_reporting_config: #{ min: 0, max: 21600, change: 0 }, percentage_reporting_config: #{ min: 0, max: 21600, change: 0 } }),
        illuminance(#{ reporting: #{ min: 0, max: 21600, change: 0 } }),
        temperature(#{ reporting: #{ min: 0, max: 21600, change: 0 } }),
        humidity(#{ reporting: #{ min: 0, max: 21600, change: 0 } }),
    ],
});
