// AduroSmart 81812/81814 — ERIA Tunable White Bulb
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81812/81814").

device(#{
    fingerprint: [
        #{ model_id: "AD-CTW123001", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "AD-CTW123001", manufacturer_name: "ERIA" },
        #{ model_id: "AD-CTW123001", manufacturer_name: "AduroSmart Eria" },
        #{ model_id: "AD-CTW143001", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "AD-CTW143001", manufacturer_name: "ERIA" },
        #{ model_id: "AD-CTW143001", manufacturer_name: "AduroSmart Eria" },
        #{ model_id: "AD-ColorTemperature3001", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "AD-ColorTemperature3001", manufacturer_name: "ERIA" },
        #{ model_id: "AD-ColorTemperature3001", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "81812/81814",
    vendor: "AduroSmart",
    description: "ERIA Tunable White Bulb",

    extend: [
        light(#{ power_on_behavior: false, color_temp: #{ range: [153, 500] } }),
    ],
});
