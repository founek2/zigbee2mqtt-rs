// Selena SC0002 — Desktop environmental monitoring station
// Port of the zigbee-herdsman-converters definition (src/devices/selena.ts, "SC0002").

device(#{
    zigbee_model: ["SC0002"],
    model: "SC0002",
    vendor: "Selena",
    description: "Desktop environmental monitoring station",
    version: "0.0.1",

    extend: [
        temperature(),
        pressure(),
        humidity(),
        illuminance(),
        numeric(#{ name: "co2", cluster: "msCO2", label: "CO2", attribute: "measuredValue", reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 5e-05 }, description: "Measured value", unit: "ppm", scale: 1e-06, access: "STATE_GET" }),
    ],
});
