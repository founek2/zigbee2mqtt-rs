// Shenzhen Homa HOMA1001_CT — Smart LED driver CT
// Port of the zigbee-herdsman-converters definition (src/devices/shenzhen_homa.ts, "HOMA1001_CT").

device(#{
    fingerprint: [
        #{ model_id: "HOMA1001", endpoints: [#{ id: 11, profile_id: 49246, device_id: 544, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }, #{ id: 13, profile_id: 49246, device_id: 57694, input_clusters: [4096], output_clusters: [4096] }] },
    ],
    model: "HOMA1001_CT",
    vendor: "Shenzhen Homa",
    description: "Smart LED driver CT",

    extend: [
        light(),
    ],
});
