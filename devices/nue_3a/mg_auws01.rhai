// Nue / 3A MG-AUWS01 — Smart Double GPO
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "MG-AUWS01").

device(#{
    zigbee_model: ["FNB56-SKT1DHG1.4"],
    model: "MG-AUWS01",
    vendor: "Nue / 3A",
    description: "Smart Double GPO",

    extend: [
        device_endpoints(#{ endpoints: [["left", 11], ["right", 12]] }),
        on_off(#{ endpoint_names: ["left", "right"] }),
    ],
});
