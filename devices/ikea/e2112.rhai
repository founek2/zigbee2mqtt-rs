// IKEA E2112 — VINDSTYRKA air quality and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E2112").

device(#{
    zigbee_model: ["VINDSTYRKA"],
    model: "E2112",
    vendor: "IKEA",
    description: "VINDSTYRKA air quality and humidity sensor",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        custom_cluster("manuSpecificIkeaVocIndexMeasurement", 64638, #{ "measuredValue": #{ id: 0, type: 57, manufacturer_code: 4476 }, "measuredMinValue": #{ id: 1, type: 57, manufacturer_code: 4476 }, "measuredMaxValue": #{ id: 2, type: 57, manufacturer_code: 4476 } }, #{ manufacturer_code: 4476 }),
        custom_cluster("pm25Measurement", 1066, #{ "measuredValue": #{ id: 0, type: 57 } }),
        temperature(),
        humidity(),
        numeric(#{ name: "pm25", cluster: "pm25Measurement", attribute: "measuredValue", reporting: #{ min: "1_MINUTE", max: "2_MINUTES", change: 2 }, description: "Measured PM2.5 (particulate matter) concentration", unit: "µg/m³", access: "STATE_GET" }),
        numeric(#{ name: "voc_index", label: "VOC index", cluster: "manuSpecificIkeaVocIndexMeasurement", attribute: "measuredValue", reporting: #{ min: "1_MINUTE", max: "2_MINUTES", change: 1 }, description: "Sensirion VOC index: 100 = average, <100 = less tVOC, >100 = more tVOC", access: "STATE_GET" }),
    ],
});
