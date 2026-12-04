// EcoDim Eco-Dim.07/Eco-Dim.10 — Zigbee LED dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/ecodim.ts, "Eco-Dim.07/Eco-Dim.10").

device(#{
    zigbee_model: ["eco-dim07-zigbee", "eco-dim07-Pro-zigbee", "eco-dim10-zigbee"],
    fingerprint: [
        #{ type: "Router", manufacturer_id: 4714, model_id: "Dimmer-Switch-ZB3.0" },
        #{ type: "Router", manufacturer_name: "EcoDim BV", model_id: "EcoDim-Zigbee 3.0", endpoints: [#{ id: 1, profile_id: 260, device_id: 257, input_clusters: [0, 3, 4, 5, 6, 8, 2821, 4096], output_clusters: [25] }, #{ id: 242, profile_id: 41440, device_id: 97, input_clusters: [], output_clusters: [33] }] },
        #{ type: "Router", manufacturer_name: "EcoDim BV", model_id: "EcoDim-Zigbee 3.0", endpoints: [#{ id: 1, profile_id: 260, device_id: 257, input_clusters: [0, 3, 4, 5, 6, 8, 4096], output_clusters: [25] }, #{ id: 242, profile_id: 41440, device_id: 97, input_clusters: [], output_clusters: [33] }] },
        #{ type: "Router", manufacturer_name: "EcoDim BV", model_id: "EcoDim-Zigbee 3.0", endpoints: [#{ id: 1, profile_id: 260, device_id: 257, input_clusters: [0, 3, 4, 5, 6, 8, 2821, 4096], output_clusters: [25] }, #{ id: 67, input_clusters: [], output_clusters: [] }, #{ id: 242, profile_id: 41440, device_id: 97, input_clusters: [], output_clusters: [33] }] },
    ],
    model: "Eco-Dim.07/Eco-Dim.10",
    vendor: "EcoDim",
    description: "Zigbee LED dimmer",
    ota: true,

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
