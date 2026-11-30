// AduroSmart 81895 — ERIA Colors & White Candelabra
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81895").

device(#{
    fingerprint: [
        #{ model_id: "AD-E14RGBW3001", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "AD-E14RGBW3001", manufacturer_name: "ERIA" },
        #{ model_id: "AD-E14RGBW3001", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "81895",
    vendor: "AduroSmart",
    description: "ERIA Colors & White Candelabra",

    extend: [
        light(#{ power_on_behavior: false, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
