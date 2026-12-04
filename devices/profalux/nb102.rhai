// Profalux NB102 — Cover remote
// Port of the zigbee-herdsman-converters definition (src/devices/profalux.ts, "NB102").

device(#{
    zigbee_model: ["MAI-ZTS"],
    fingerprint: [
        #{ manufacturer_id: 4368, endpoints: [#{ id: 1, profile_id: 260, device_id: 513, input_clusters: [0, 3, 21], output_clusters: [3, 4, 5, 6, 8, 256, 64544, 64545] }] },
    ],
    model: "NB102",
    vendor: "Profalux",
    description: "Cover remote",
});
