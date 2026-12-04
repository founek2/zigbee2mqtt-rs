// EcoDim Eco-Dim.05 — LED dimmer duo 2x 0-100W
// Port of the zigbee-herdsman-converters definition (src/devices/ecodim.ts, "Eco-Dim.05").

device(#{
    zigbee_model: ["Eco-Dim.05 Zigbee", "eco-dim05-zigbee"],
    fingerprint: [
        #{ type: "Router", manufacturer_name: "EcoDim BV", model_id: "EcoDim-Zigbee 3.0", endpoints: [#{ id: 1, profile_id: 260, input_clusters: [0, 3, 4, 5, 6, 8, 2821, 4096], output_clusters: [25] }, #{ id: 2, profile_id: 260, input_clusters: [0, 3, 4, 5, 6, 8], output_clusters: [] }, #{ id: 242, profile_id: 41440, input_clusters: [], output_clusters: [33] }] },
        #{ type: "Router", manufacturer_name: "EcoDim BV", model_id: "EcoDim-Zigbee 3.0", endpoints: [#{ id: 1, profile_id: 260, input_clusters: [0, 3, 4, 5, 6, 8, 4096], output_clusters: [25] }, #{ id: 2, profile_id: 260, input_clusters: [0, 3, 4, 5, 6, 8, 4096], output_clusters: [25] }, #{ id: 242, profile_id: 41440, input_clusters: [], output_clusters: [33] }] },
    ],
    model: "Eco-Dim.05",
    vendor: "EcoDim",
    description: "LED dimmer duo 2x 0-100W",

    extend: [
        device_endpoints(#{ endpoints: [["left", 2], ["right", 1]] }),
        light(#{ effect: false, configure_reporting: true, endpoint_names: ["left", "right"] }),
    ],
});
