// Gledopto GL-C-008-1ID — Zigbee LED Controller RGB+CCT (1 ID)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-008-1ID").

device(#{
    zigbee_model: ["GL-C-008"],
    fingerprint: [
        #{ type: "Router", manufacturer_name: "GLEDOPTO", model_id: "GLEDOPTO", endpoints: [#{ id: 11, profile_id: 49246, device_id: 528, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }, #{ id: 13, profile_id: 49246, device_id: 57694, input_clusters: [4096], output_clusters: [4096] }] },
    ],
    model: "GL-C-008-1ID",
    vendor: "Gledopto",
    description: "Zigbee LED Controller RGB+CCT (1 ID)",
    disable_default_response: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
