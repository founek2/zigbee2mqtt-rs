// EFEKTA EFEKTA_eON213wz — Mini weather station, digital barometer, forecast, charts, temperature, humidity
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_eON213wz").

device(#{
    zigbee_model: ["EFEKTA_eON213wz"],
    model: "EFEKTA_eON213wz",
    vendor: "EFEKTA",
    description: "Mini weather station, digital barometer, forecast, charts, temperature, humidity",

    extend: [
        battery(#{ voltage: true, voltage_reporting_config: #{ min: 0, max: 21600, change: 0 }, percentage_reporting_config: #{ min: 0, max: 21600, change: 0 } }),
        temperature(#{ reporting: #{ min: 0, max: 21600, change: 0 } }),
        humidity(#{ reporting: #{ min: 0, max: 21600, change: 0 } }),
        numeric(#{ name: "pressure", cluster: "msPressureMeasurement", attribute: "measuredValue", reporting: #{ min: 0, max: 21600, change: 0 }, description: "The measured atmospheric pressure", unit: "kPa", scale: 10, access: "STATE_GET" }),
    ],
});
