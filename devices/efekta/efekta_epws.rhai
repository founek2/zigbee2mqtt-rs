// EFEKTA EFEKTA_ePWS — Plant watering sensor with e-ink display
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_ePWS").

device(#{
    zigbee_model: ["EFEKTA_ePWS"],
    model: "EFEKTA_ePWS",
    vendor: "EFEKTA",
    description: "Plant watering sensor with e-ink display",

    extend: [
        battery(#{ voltage: true, voltage_reporting_config: #{ min: 0, max: 21600, change: 0 }, percentage_reporting_config: #{ min: 0, max: 21600, change: 0 } }),
        numeric(#{ name: "soil_moisture", cluster: "msSoilMoisture", attribute: "measuredValue", reporting: #{ min: 0, max: 21600, change: 0 }, description: "Measured soil moisture value", unit: "%", scale: 100, access: "STATE_GET" }),
        temperature(#{ reporting: #{ min: 0, max: 21600, change: 0 } }),
    ],
});
