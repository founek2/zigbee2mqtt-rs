// AwoX 33957 — LED light with color temperature
// Port of the zigbee-herdsman-converters definition (src/devices/awox.ts, "33957").

device(#{
    fingerprint: [
        #{ type: "Router", manufacturer_name: "AwoX", model_id: "TLSR82xx", endpoints: [#{ id: 1, profile_id: 260, device_id: 268, input_clusters: [0, 3, 4, 5, 6, 8, 768, 4096, 64599], output_clusters: [6] }, #{ id: 3, profile_id: 4751, device_id: 268, input_clusters: [65360, 65361], output_clusters: [65360, 65361] }] },
        #{ type: "Router", manufacturer_name: "AwoX", model_id: "TLSR82xx", endpoints: [#{ id: 1, profile_id: 260, device_id: 268, input_clusters: [0, 3, 4, 5, 6, 8, 768, 4096, 64599], output_clusters: [6] }, #{ id: 242, profile_id: 41440, device_id: 97, input_clusters: [], output_clusters: [33] }, #{ id: 3, profile_id: 4751, device_id: 268, input_clusters: [65360, 65361], output_clusters: [65360, 65361] }] },
        #{ type: "Router", manufacturer_name: "AwoX", model_id: "TLSR82xx", endpoints: [#{ id: 1, profile_id: 260, device_id: 268, input_clusters: [0, 3, 4, 5, 6, 8, 768, 4096, 64599, 10], output_clusters: [6] }, #{ id: 242, profile_id: 41440, device_id: 97, input_clusters: [], output_clusters: [33] }, #{ id: 3, profile_id: 4751, device_id: 268, input_clusters: [65360, 65361], output_clusters: [65360, 65361] }] },
        #{ type: "Router", manufacturer_name: "AwoX", model_id: "TLSR82xx", endpoints: [#{ id: 1, profile_id: 260, device_id: 268, input_clusters: [0, 3, 4, 5, 6, 8, 768, 4096, 64599, 10], output_clusters: [6] }, #{ id: 242, profile_id: 41440, device_id: 97, input_clusters: [], output_clusters: [33] }, #{ id: 3, profile_id: 4751, device_id: 268, input_clusters: [65360, 65361, 4], output_clusters: [65360, 65361] }] },
    ],
    model: "33957",
    vendor: "AwoX",
    description: "LED light with color temperature",
    white_label: [
        #{ vendor: "EGLO", model: "12239" },
    ],

    extend: [
        light(#{ color_temp: #{ range: [153, 454] } }),
    ],
});
