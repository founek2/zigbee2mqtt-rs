// EFEKTA EFEKTA_eON213z — Temperature and humidity sensor with e-ink2.13
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_eON213z").

device(#{
    zigbee_model: ["EFEKTA_eON213z"],
    model: "EFEKTA_eON213z",
    vendor: "EFEKTA",
    description: "Temperature and humidity sensor with e-ink2.13",

    extend: [
        battery(#{ voltage: true, voltage_reporting_config: #{ min: 0, max: 21600, change: 0 }, percentage_reporting_config: #{ min: 0, max: 21600, change: 0 } }),
        temperature(#{ reporting: #{ min: 0, max: 21600, change: 0 } }),
        humidity(#{ reporting: #{ min: 0, max: 21600, change: 0 } }),
    ],
});
