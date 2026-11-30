// Megaman LC201060 — LED Candle 6W 2700K (Dimmbar)
// Port of the zigbee-herdsman-converters definition (src/devices/megaman.ts, "LC201060").

device(#{
    fingerprint: [
        #{ model_id: "ZLL-DimmableLight", manufacturer_name: "Megaman\u0000" },
    ],
    model: "LC201060",
    vendor: "Megaman",
    description: "LED Candle 6W 2700K (Dimmbar)",

    extend: [
        light(),
    ],
});
