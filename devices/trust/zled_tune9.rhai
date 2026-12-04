// Trust ZLED-TUNE9 — Smart tunable LED bulb
// Port of the zigbee-herdsman-converters definition (src/devices/trust.ts, "ZLED-TUNE9").

device(#{
    zigbee_model: ["ZLL-ColorTempera", "ZLL-ColorTemperature"],
    fingerprint: [
        #{ model_id: "ZLL-ColorTempera", manufacturer_name: "Trust International B.V.\u0000", app_version: 1, endpoints: [#{ id: 1, profile_id: 49246, device_id: 544, input_clusters: [0, 4, 3, 6, 8, 5, 768, 65535, 65535, 25], output_clusters: [0, 4, 3, 6, 8, 5, 768, 25] }, #{ id: 2, profile_id: 49246, device_id: 4096, input_clusters: [4096], output_clusters: [4096] }] },
    ],
    model: "ZLED-TUNE9",
    vendor: "Trust",
    description: "Smart tunable LED bulb",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
