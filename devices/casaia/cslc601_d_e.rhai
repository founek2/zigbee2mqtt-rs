// CASAIA CSLC601-D-E — Dry contact relay switch module in 220v AC for gas boiler
// Port of the zigbee-herdsman-converters definition (src/devices/casaia.ts, "CSLC601-D-E").

device(#{
    zigbee_model: ["CSLC601-D-E"],
    model: "CSLC601-D-E",
    vendor: "CASAIA",
    description: "Dry contact relay switch module in 220v AC for gas boiler",

    extend: [
        on_off(),
    ],
});
