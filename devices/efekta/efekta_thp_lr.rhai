// EFEKTA EFEKTA_THP_LR — DIY outdoor long-range sensor for temperature, humidity and atmospheric pressure
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_THP_LR").

device(#{
    zigbee_model: ["EFEKTA_THP_LR"],
    model: "EFEKTA_THP_LR",
    vendor: "EFEKTA",
    description: "DIY outdoor long-range sensor for temperature, humidity and atmospheric pressure",

    extend: [
        battery(#{ voltage: true, voltage_reporting_config: #{ min: 0, max: 64800, change: 0 }, percentage_reporting_config: #{ min: 0, max: 64800, change: 0 } }),
        temperature(#{ reporting: #{ min: 0, max: 64800, change: 0 } }),
        humidity(#{ reporting: #{ min: 0, max: 64800, change: 0 } }),
        numeric(#{ name: "pressure", cluster: "msPressureMeasurement", attribute: "measuredValue", reporting: #{ min: 0, max: 64800, change: 0 }, description: "The measured atmospheric pressure", unit: "kPa", scale: 10, access: "STATE_GET" }),
    ],
});
