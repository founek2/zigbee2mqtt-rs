// AduroSmart Extended Color WS Strip V1.0 — ERIA Sync Gaming LED Lightstrip
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "Extended Color WS Strip V1.0").

device(#{
    fingerprint: [
        #{ model_id: "Extended Color WS Strip V1.0", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "Extended Color WS Strip V1.0", manufacturer_name: "ERIA" },
        #{ model_id: "Extended Color WS Strip V1.0", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "Extended Color WS Strip V1.0",
    vendor: "AduroSmart",
    description: "ERIA Sync Gaming LED Lightstrip",

    extend: [
        light(#{ power_on_behavior: false, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
