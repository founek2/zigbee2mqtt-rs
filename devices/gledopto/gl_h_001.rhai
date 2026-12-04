// Gledopto GL-H-001 — Zigbee RF Hub
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-H-001").

device(#{
    fingerprint: [
        #{ type: "Router", manufacturer_name: "GLEDOPTO", model_id: "GL-H-001", endpoints: [#{ id: 11, profile_id: 49246, device_id: 528, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }, #{ id: 13, profile_id: 49246, device_id: 528, input_clusters: [4096], output_clusters: [4096] }] },
    ],
    model: "GL-H-001",
    vendor: "Gledopto",
    description: "Zigbee RF Hub",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
