// Nexelec Open'R — Open'R CO2, Temperature and Humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/nexelec.ts, "Open'R").

device(#{
    zigbee_model: ["Air Quality Sensor Nexelec"],
    model: "Open'R",
    vendor: "Nexelec",
    description: "Open'R CO2, Temperature and Humidity sensor",

    extend: [
        temperature(),
        humidity(),
        numeric(#{ name: "co2", cluster: "msCO2", label: "CO2", attribute: "measuredValue", reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 5e-05 }, description: "Measured value", unit: "ppm", scale: 1e-06, access: "STATE_GET" }),
        battery(),
        identify(),
    ],
});
