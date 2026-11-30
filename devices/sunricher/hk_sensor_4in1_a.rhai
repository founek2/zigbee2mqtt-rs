// Sunricher HK-SENSOR-4IN1-A — 4IN1 Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "HK-SENSOR-4IN1-A").

device(#{
    zigbee_model: ["HK-SENSOR-4IN1-A"],
    model: "HK-SENSOR-4IN1-A",
    vendor: "Sunricher",
    description: "4IN1 Sensor",

    extend: [
        battery(#{ dont_divide_percentage: true }),
        identify(),
        occupancy(),
        temperature(),
        humidity(),
        illuminance(),
    ],
});
