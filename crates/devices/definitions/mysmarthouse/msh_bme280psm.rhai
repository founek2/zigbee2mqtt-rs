// MySmartHouse msh.bme280psm — MSH outdoor thermometer with BME280
// Port of the zigbee-herdsman-converters definition (src/devices/msh.ts, "msh.bme280psm").

device(#{
    zigbee_model: ["msh.bme280psm"],
    model: "msh.bme280psm",
    vendor: "MySmartHouse",
    description: "MSH outdoor thermometer with BME280",
    version: "0.0.1",

    extend: [
        battery(),
        temperature(),
        humidity(),
        pressure(),
    ],
});
