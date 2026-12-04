// Bega 70049 — Zigbee control module DALI
// Port of the zigbee-herdsman-converters definition (src/devices/bega.ts, "70049").

device(#{
    fingerprint: [
        #{ type: "Router", manufacturer_name: "BEGA Gantenbrink-Leuchten KG", model_id: "", endpoints: [#{ id: 1, profile_id: 260, device_id: 258, input_clusters: [0, 3, 4, 5, 6, 8, 9, 768, 769, 64733], output_clusters: [25] }] },
    ],
    model: "70049",
    vendor: "Bega",
    description: "Zigbee control module DALI",

    extend: [
        light(),
    ],
});
