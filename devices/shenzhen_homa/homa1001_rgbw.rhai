// Shenzhen Homa HOMA1001_RGBW — Smart LED driver RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/shenzhen_homa.ts, "HOMA1001_RGBW").

device(#{
    fingerprint: [
        #{ model_id: "HOMA1001", endpoints: [#{ id: 10, profile_id: 49246, device_id: 256, input_clusters: [0, 3, 4, 5, 6, 8], output_clusters: [] }, #{ id: 11, profile_id: 49246, device_id: 528, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }, #{ id: 13, profile_id: 49246, device_id: 57694, input_clusters: [4096], output_clusters: [4096] }] },
    ],
    model: "HOMA1001_RGBW",
    vendor: "Shenzhen Homa",
    description: "Smart LED driver RGBW",

    extend: [
        device_endpoints(#{ endpoints: [["white", 10], ["rgb", 11]] }),
        light(#{ endpoint_names: ["white", "rgb"], color: true }),
    ],
});
