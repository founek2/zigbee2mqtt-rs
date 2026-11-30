// EFEKTA EFEKTA_T1_Y_LR — Temperature sensor DS18B20, AAA bsttery, signal amplifier, works in Tuya
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_T1_Y_LR").

device(#{
    zigbee_model: ["EFEKTA_T1_Y_LR"],
    model: "EFEKTA_T1_Y_LR",
    vendor: "EFEKTA",
    description: "Temperature sensor DS18B20, AAA bsttery, signal amplifier, works in Tuya",

    extend: [
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: false, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        battery(#{ percentage: true, low_status: true, voltage: true, percentage_reporting: false, voltage_reporting: false }),
    ],
});
