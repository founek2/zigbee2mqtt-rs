// Gledopto GL-C-008-2ID — Zigbee LED Controller RGB+CCT (2 ID)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-008-2ID").

device(#{
    fingerprint: [
        #{ type: "Router", manufacturer_name: "GLEDOPTO", model_id: "GL-C-007", endpoints: [#{ id: 11, profile_id: 49246, device_id: 528, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }, #{ id: 13, profile_id: 49246, device_id: 57694, input_clusters: [4096], output_clusters: [4096] }, #{ id: 15, profile_id: 49246, device_id: 544, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }] },
        #{ type: "Router", manufacturer_name: "GLEDOPTO", model_id: "GL-C-007", endpoints: [#{ id: 11, profile_id: 49246, device_id: 528, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }, #{ id: 12, profile_id: 260, device_id: 258, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }, #{ id: 13, profile_id: 49246, device_id: 57694, input_clusters: [4096], output_clusters: [4096] }, #{ id: 15, profile_id: 49246, device_id: 256, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }] },
    ],
    model: "GL-C-008-2ID",
    vendor: "Gledopto",
    description: "Zigbee LED Controller RGB+CCT (2 ID)",
    disable_default_response: #{ endpoint: [12] },
    endpoints: #{ rgb: 11, cct: 15 },

    exposes: [
        e::light().with_brightness().with_color(["xy"]).with_endpoint("rgb"),
        e::light().with_brightness().with_color_temp([158, 495]).with_color_temp_startup([158, 495]).with_endpoint("cct"),
    ],

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
