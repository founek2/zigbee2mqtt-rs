// AduroSmart AD-GU10RGB3001 — ERIA Colors & White Spotlight
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "AD-GU10RGB3001").

device(#{
    fingerprint: [
        #{ model_id: "AD-GU10RGB3001", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "AD-GU10RGB3001", manufacturer_name: "ERIA" },
        #{ model_id: "AD-GU10RGB3001", manufacturer_name: "AduroSmart Eria" },
        #{ model_id: "AD-GU10RGBW3001", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "AD-GU10RGBW3001", manufacturer_name: "ERIA" },
        #{ model_id: "AD-GU10RGBW3001", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "AD-GU10RGB3001",
    vendor: "AduroSmart",
    description: "ERIA Colors & White Spotlight",

    extend: [
        light(#{ power_on_behavior: false, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
