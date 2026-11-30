// IMOU ZTM1-EN — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/imou.ts, "ZTM1-EN").

device(#{
    zigbee_model: ["ZTM1-EN", "ZTM2-EN"],
    model: "ZTM1-EN",
    vendor: "IMOU",
    description: "Temperature and humidity sensor",

    extend: [
        battery(),
        temperature(),
        humidity(),
    ],
});
