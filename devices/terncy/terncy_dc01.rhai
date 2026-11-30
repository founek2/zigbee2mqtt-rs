// TERNCY TERNCY-DC01 — Temperature & contact sensor 
// Port of the zigbee-herdsman-converters definition (src/devices/terncy.ts, "TERNCY-DC01").

device(#{
    zigbee_model: ["TERNCY-DC01"],
    model: "TERNCY-DC01",
    vendor: "TERNCY",
    description: "Temperature & contact sensor ",

    extend: [
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 100 }, description: "Measured temperature value", unit: "°C", scale: 10, access: "STATE_GET" }),
        binary(#{ name: "contact", cluster: "genBinaryInput", attribute: "presentValue", value_on: [true, 1], value_off: [false, 0], description: "Indicates if the contact is closed (= true) or open (= false)" }),
        battery(#{ dont_divide_percentage: true }),
    ],
});
