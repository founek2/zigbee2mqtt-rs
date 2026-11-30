// AduroSmart AD-DL6CT3001 — ERIA Tunable White 5/6’’ Downlight
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "AD-DL6CT3001").

device(#{
    fingerprint: [
        #{ model_id: "AD-DL6CT3001", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "AD-DL6CT3001", manufacturer_name: "ERIA" },
        #{ model_id: "AD-DL6CT3001", manufacturer_name: "AduroSmart Eria" },
        #{ model_id: "AD-DL6CTW3001", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "AD-DL6CTW3001", manufacturer_name: "ERIA" },
        #{ model_id: "AD-DL6CTW3001", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "AD-DL6CT3001",
    vendor: "AduroSmart",
    description: "ERIA Tunable White 5/6’’ Downlight",

    extend: [
        light(#{ power_on_behavior: false, color_temp: #{ range: [153, 500] } }),
    ],
});
