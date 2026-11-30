// Somfy 1871215B — Connected plug E type with power monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1871215B").

device(#{
    zigbee_model: ["1871215B"],
    model: "1871215B",
    vendor: "Somfy",
    description: "Connected plug E type with power monitoring",

    extend: [
        on_off(),
        electricity_meter(),
    ],
});
