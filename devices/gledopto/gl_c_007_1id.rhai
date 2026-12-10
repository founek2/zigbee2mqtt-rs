// Gledopto GL-C-007-1ID — Zigbee LED Controller RGBW (1 ID)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-007-1ID").

device(#{
    fingerprint: [
        #{ type: "Router", manufacturer_name: "GLEDOPTO", model_id: "GL-C-007", endpoints: [#{ id: 11, profile_id: 49246, device_id: 528, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }, #{ id: 13, profile_id: 49246, device_id: 528, input_clusters: [4096], output_clusters: [4096] }] },
        #{ type: "Router", manufacturer_name: "GLEDOPTO", model_id: "GL-C-007", endpoints: [#{ id: 11, profile_id: 49246, device_id: 528, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }, #{ id: 12, profile_id: 260, device_id: 258, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }, #{ id: 13, profile_id: 49246, device_id: 57694, input_clusters: [4096], output_clusters: [4096] }] },
        #{ type: "Router", manufacturer_name: "GLEDOPTO", model_id: "GL-C-007", endpoints: [#{ id: 11, profile_id: 260, device_id: 269, input_clusters: [0, 3, 4, 5, 6, 8, 768, 4096], output_clusters: [25] }, #{ id: 242, profile_id: 41440, device_id: 97, input_clusters: [], output_clusters: [33] }] },
    ],
    model: "GL-C-007-1ID",
    vendor: "Gledopto",
    description: "Zigbee LED Controller RGBW (1 ID)",
    disable_default_response: #{ endpoint: [12] },

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
