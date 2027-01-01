// Yandex YNDX_00529 — Temperature and humidity and pressure sensor
// Port of the zigbee-herdsman-converters definition (src/devices/yandex.ts, "YNDX_00529").

device(#{
    zigbee_model: ["YNDX-00529"],
    model: "YNDX_00529",
    vendor: "Yandex",
    description: "Temperature and humidity and pressure sensor",
    version: "0.0.1",
    ota: true,

    extend: [
        temperature(),
        humidity(),
        pressure(),
        battery(#{ voltage: true }),
    ],
});
