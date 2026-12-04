// Shenzhen Homa HOMA1001_SC — Smart LED driver SC
// Port of the zigbee-herdsman-converters definition (src/devices/shenzhen_homa.ts, "HOMA1001_SC").

device(#{
    fingerprint: [
        #{ model_id: "HOMA1001", endpoints: [#{ id: 11, profile_id: 49246, device_id: 256, input_clusters: [0, 3, 4, 5, 6, 8], output_clusters: [] }, #{ id: 13, profile_id: 49246, device_id: 57694, input_clusters: [4096], output_clusters: [4096] }] },
    ],
    model: "HOMA1001_SC",
    vendor: "Shenzhen Homa",
    description: "Smart LED driver SC",

    extend: [
        light(),
    ],
});
