// Gledopto GL-C-009 — Zigbee LED Controller W
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-009").

device(#{
    zigbee_model: ["GL-C-009"],
    fingerprint: [
        #{ type: "Router", manufacturer_name: "GLEDOPTO", model_id: "GLEDOPTO", endpoints: [#{ id: 11, profile_id: 49246, device_id: 256, input_clusters: [0, 3, 4, 5, 6, 8], output_clusters: [] }, #{ id: 13, profile_id: 49246, device_id: 57694, input_clusters: [4096], output_clusters: [4096] }] },
    ],
    model: "GL-C-009",
    vendor: "Gledopto",
    description: "Zigbee LED Controller W",

    extend: [
        gledopto_light(#{ power_on_behavior: false }),
    ],
});
