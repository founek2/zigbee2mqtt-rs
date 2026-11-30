// AduroSmart E1XCTW3001 — ERIA Tunable White Candelabra
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "E1XCTW3001").

device(#{
    fingerprint: [
        #{ model_id: "AD-E1XCTW3001", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "AD-E1XCTW3001", manufacturer_name: "ERIA" },
        #{ model_id: "AD-E1XCTW3001", manufacturer_name: "AduroSmart Eria" },
        #{ model_id: "AD-E1XCT3001", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "AD-E1XCT3001", manufacturer_name: "ERIA" },
        #{ model_id: "AD-E1XCT3001", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "E1XCTW3001",
    vendor: "AduroSmart",
    description: "ERIA Tunable White Candelabra",

    extend: [
        light(#{ power_on_behavior: false, color_temp: #{ range: [153, 500] } }),
    ],
});
