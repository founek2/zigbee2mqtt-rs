// Nue / 3A HGZB-42 — Smart light switch - 2 gang v2.0
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-42").

device(#{
    zigbee_model: ["FNB56-ZSW02LX2.0"],
    fingerprint: [
        #{ type: "Router", manufacturer_name: "3A Smart Home DE", model_id: "LXN-2S27LX1.0", endpoints: [#{ id: 11, profile_id: 49246, device_id: 0, input_clusters: [0, 4, 3, 6, 5, 4096, 8], output_clusters: [25] }, #{ id: 12, profile_id: 49246, device_id: 0, input_clusters: [0, 4, 3, 6, 5, 8], output_clusters: [25] }] },
    ],
    model: "HGZB-42",
    vendor: "Nue / 3A",
    description: "Smart light switch - 2 gang v2.0",

    extend: [
        device_endpoints(#{ endpoints: [["top", 11], ["bottom", 12]] }),
        on_off(#{ endpoint_names: ["top", "bottom"], configure_reporting: false }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 11 }),
        zcl::bind("genOnOff", #{ endpoint: 12 }),
    ],
});
