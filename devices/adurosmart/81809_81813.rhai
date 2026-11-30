// AduroSmart 81809/81813 — ERIA Colors & White Bulb
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81809/81813").

device(#{
    fingerprint: [
        #{ model_id: "AD-RGBW3001", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "AD-RGBW3001", manufacturer_name: "ERIA" },
        #{ model_id: "AD-RGBW3001", manufacturer_name: "AduroSmart Eria" },
        #{ model_id: "AD-RGBWH3001", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "AD-RGBWH3001", manufacturer_name: "ERIA" },
        #{ model_id: "AD-RGBWH3001", manufacturer_name: "AduroSmart Eria" },
        #{ model_id: "AD-BR3RGBW3001", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "AD-BR3RGBW3001", manufacturer_name: "ERIA" },
        #{ model_id: "AD-BR3RGBW3001", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "81809/81813",
    vendor: "AduroSmart",
    description: "ERIA Colors & White Bulb",

    extend: [
        light(#{ power_on_behavior: false, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
