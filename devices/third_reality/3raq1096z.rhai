// Third Reality 3RAQ1096Z — Smart air quality sensor
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RAQ1096Z").

device(#{
    zigbee_model: ["3RAQ1096Z"],
    model: "3RAQ1096Z",
    vendor: "Third Reality",
    description: "Smart air quality sensor",
    ota: true,

    extend: [
        temperature(),
        humidity(),
        numeric(#{ name: "co2", cluster: "msCO2", label: "CO2", attribute: "measuredValue", reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 5e-05 }, description: "Measured value", unit: "ppm", scale: 1e-06, access: "STATE_GET" }),
        custom_cluster("3rAirQualitySensorCluster", 1070, #{ "vocIndex": #{ id: 256, type: 35, manufacturer_code: 5127 } }, #{ manufacturer_code: 5127 }),
        numeric(#{ name: "voc_index", cluster: "3rAirQualitySensorCluster", attribute: "vocIndex", unit: "VOC Index points", description: "Measured VOC Index", access: "STATE_GET" }),
    ],
});
