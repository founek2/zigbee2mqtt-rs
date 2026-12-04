// AwoX 33943/33944/33946 — LED RGB & brightness
// Port of the zigbee-herdsman-converters definition (src/devices/awox.ts, "33943/33944/33946").

device(#{
    zigbee_model: ["ESMLzm_c5_GU10"],
    fingerprint: [
        #{ type: "Router", manufacturer_name: "AwoX", model_id: "TLSR82xx", endpoints: [#{ id: 1, profile_id: 260, device_id: 269, input_clusters: [0, 3, 4, 5, 6, 8, 768, 4096, 64599, 10], output_clusters: [6] }, #{ id: 3, profile_id: 4751, device_id: 269, input_clusters: [65360, 65361], output_clusters: [65360, 65361] }, #{ id: 242, profile_id: 41440, device_id: 97, input_clusters: [], output_clusters: [33] }] },
        #{ type: "Router", manufacturer_name: "AwoX", model_id: "TLSR82xx", endpoints: [#{ id: 1, profile_id: 260, device_id: 269, input_clusters: [0, 3, 4, 5, 6, 8, 768, 4096, 64599, 10], output_clusters: [6] }, #{ id: 3, profile_id: 4751, device_id: 269, input_clusters: [65360, 65361, 4], output_clusters: [65360, 65361] }, #{ id: 242, profile_id: 41440, device_id: 97, input_clusters: [], output_clusters: [33] }] },
        #{ type: "Router", manufacturer_name: "AwoX", model_id: "TLSR82xx", endpoints: [#{ id: 1, profile_id: 260, device_id: 258, input_clusters: [0, 3, 4, 5, 6, 8, 768, 4096], output_clusters: [6, 25] }, #{ id: 3, profile_id: 49152, device_id: 258, input_clusters: [65360, 65361], output_clusters: [65360, 65361] }] },
        #{ type: "Router", manufacturer_name: "AwoX", model_id: "TLSR82xx", endpoints: [#{ id: 1, profile_id: 260, device_id: 269, input_clusters: [0, 3, 4, 5, 6, 8, 768, 4096, 64599], output_clusters: [6] }, #{ id: 3, profile_id: 4751, device_id: 269, input_clusters: [65360, 65361], output_clusters: [65360, 65361] }, #{ id: 242, profile_id: 41440, device_id: 97, input_clusters: [], output_clusters: [33] }] },
        #{ type: "Router", manufacturer_name: "AwoX", model_id: "TLSR82xx", endpoints: [#{ id: 1, profile_id: 260, device_id: 269, input_clusters: [0, 3, 4, 5, 6, 8, 768, 4096, 64599], output_clusters: [6] }, #{ id: 3, profile_id: 4751, device_id: 269, input_clusters: [65360, 65361], output_clusters: [65360, 65361] }] },
    ],
    model: "33943/33944/33946",
    vendor: "AwoX",
    description: "LED RGB & brightness",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
