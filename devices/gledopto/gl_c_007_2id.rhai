// Gledopto GL-C-007-2ID — Zigbee LED Controller RGBW (2 ID)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-007-2ID").

device(#{
    fingerprint: [
        #{ type: "Router", manufacturer_name: "GLEDOPTO", model_id: "GL-C-007", endpoints: [#{ id: 11, profile_id: 49246, device_id: 528, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }, #{ id: 13, profile_id: 49246, device_id: 57694, input_clusters: [4096], output_clusters: [4096] }, #{ id: 15, profile_id: 49246, device_id: 256, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }] },
        #{ type: "Router", manufacturer_name: "GLEDOPTO", model_id: "GL-C-009", endpoints: [#{ id: 11, profile_id: 49246, device_id: 528, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }, #{ id: 13, profile_id: 49246, device_id: 57694, input_clusters: [4096], output_clusters: [4096] }, #{ id: 15, profile_id: 49246, device_id: 256, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }] },
        #{ type: "Router", manufacturer_name: "GLEDOPTO", model_id: "GLEDOPTO", endpoints: [#{ id: 10, profile_id: 49246, device_id: 256, input_clusters: [0, 3, 4, 5, 6, 8], output_clusters: [] }, #{ id: 11, profile_id: 49246, device_id: 528, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }, #{ id: 13, profile_id: 49246, device_id: 57694, input_clusters: [4096], output_clusters: [4096] }] },
        #{ type: "Router", manufacturer_name: "GLEDOPTO", model_id: "GLEDOPTO", endpoints: [#{ id: 10, profile_id: 260, device_id: 256, input_clusters: [0, 3, 4, 5, 6, 8], output_clusters: [] }, #{ id: 11, profile_id: 260, device_id: 528, input_clusters: [0, 3, 4, 5, 6, 8, 768], output_clusters: [] }, #{ id: 13, profile_id: 49246, device_id: 57694, input_clusters: [4096], output_clusters: [4096] }] },
    ],
    model: "GL-C-007-2ID",
    vendor: "Gledopto",
    description: "Zigbee LED Controller RGBW (2 ID)",
    endpoints: |device| {
        if device.get_endpoint(10) != () && device.get_endpoint(11) != () && device.get_endpoint(13) != () {
            return #{ rgb: 11, white: 10 };
        }
        if device.get_endpoint(11) != () && device.get_endpoint(12) != () && device.get_endpoint(13) != () {
            return #{ rgb: 11, white: 12 };
        }
        #{ rgb: 11, white: 15 }
    },

    exposes: [
        e::light().with_brightness().with_color_temp([150, 500]).with_color_temp_startup([150, 500]).with_color(["xy"]).with_endpoint("rgb"),
        e::light().with_brightness().with_endpoint("white"),
    ],

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
