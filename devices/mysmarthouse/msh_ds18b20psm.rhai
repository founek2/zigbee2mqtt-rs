// MySmartHouse msh.ds18b20psm — MSH outdoor thermometer with DS18B20
// Port of the zigbee-herdsman-converters definition (src/devices/msh.ts, "msh.ds18b20psm").

device(#{
    zigbee_model: ["msh.ds18b20psm"],
    model: "msh.ds18b20psm",
    vendor: "MySmartHouse",
    description: "MSH outdoor thermometer with DS18B20",

    extend: [
        battery(),
        temperature(),
    ],
});
