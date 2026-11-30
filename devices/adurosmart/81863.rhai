// AduroSmart 81863 — ERIA Extended Colors LED Lightstrip
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81863").

device(#{
    fingerprint: [
        #{ model_id: "Extended Color LED Strip V1.0", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "Extended Color LED Strip V1.0", manufacturer_name: "ERIA" },
        #{ model_id: "Extended Color LED Strip V1.0", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "81863",
    vendor: "AduroSmart",
    description: "ERIA Extended Colors LED Lightstrip",

    extend: [
        light(#{ power_on_behavior: false, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
