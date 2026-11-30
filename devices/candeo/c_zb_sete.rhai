// Candeo C-ZB-SETE — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-SETE").

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-SETE", manufacturer_name: "Candeo" },
    ],
    model: "C-ZB-SETE",
    vendor: "Candeo",
    description: "Temperature & humidity sensor",

    extend: [
        temperature(),
        humidity(),
        battery(),
    ],
});
