// Slacky-DIY SLACKY_DIY_CO2_SENSOR_R01 — Tuya CO2 sensor with custom Firmware
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "SLACKY_DIY_CO2_SENSOR_R01").

device(#{
    zigbee_model: ["Tuya_CO2Sensor_r01"],
    model: "SLACKY_DIY_CO2_SENSOR_R01",
    vendor: "Slacky-DIY",
    description: "Tuya CO2 sensor with custom Firmware",
    ota: true,

    extend: [
        numeric(#{ name: "co2", cluster: "msCO2", label: "CO2", attribute: "measuredValue", reporting: #{ min: 10, max: 300, change: 1e-06 }, description: "Measured value", unit: "ppm", scale: 1e-06, access: "STATE_GET" }),
    ],
});
