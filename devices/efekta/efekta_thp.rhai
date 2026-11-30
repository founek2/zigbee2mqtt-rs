// EFEKTA EFEKTA_THP — DIY temperature, humidity and atmospheric pressure sensor, long battery life
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_THP").

device(#{
    zigbee_model: ["EFEKTA_THP"],
    model: "EFEKTA_THP",
    vendor: "EFEKTA",
    description: "DIY temperature, humidity and atmospheric pressure sensor, long battery life",

    extend: [
        battery(#{ voltage: true, voltage_reporting_config: #{ min: 0, max: 21600, change: 0 }, percentage_reporting_config: #{ min: 0, max: 21600, change: 0 } }),
        temperature(#{ reporting: #{ min: 0, max: 21600, change: 0 } }),
        humidity(#{ reporting: #{ min: 0, max: 21600, change: 0 } }),
        numeric(#{ name: "pressure", cluster: "msPressureMeasurement", attribute: "measuredValue", reporting: #{ min: 0, max: 21600, change: 0 }, description: "The measured atmospheric pressure", unit: "kPa", scale: 10, access: "STATE_GET" }),
    ],
});
