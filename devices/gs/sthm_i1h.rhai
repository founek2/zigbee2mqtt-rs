// GS STHM-I1H — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/gs.ts, "STHM-I1H").

device(#{
    zigbee_model: ["STHM-I1H"],
    model: "STHM-I1H",
    vendor: "GS",
    description: "Temperature and humidity sensor",

    extend: [
        temperature(),
        humidity(),
        battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 }, voltage: true }),
    ],
});
