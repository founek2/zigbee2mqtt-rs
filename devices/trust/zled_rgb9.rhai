// Trust ZLED-RGB9 — Smart RGB LED bulb
// Port of the zigbee-herdsman-converters definition (src/devices/trust.ts, "ZLED-RGB9").

device(#{
    fingerprint: [
        #{ model_id: "ZLL-ExtendedColo", manufacturer_name: "Trust International B.V.\u0000", app_version: 1, endpoints: [#{ id: 1, profile_id: 49246, device_id: 4096, input_clusters: [4096], output_clusters: [4096] }, #{ id: 2, profile_id: 49246, device_id: 528, input_clusters: [0, 4, 3, 6, 8, 5, 768, 65535, 25], output_clusters: [0, 4, 3, 6, 8, 5, 768, 25] }] },
    ],
    model: "ZLED-RGB9",
    vendor: "Trust",
    description: "Smart RGB LED bulb",
    endpoints: #{ "default": 2 },

    extend: [
        light(#{ color_temp: #{ range: [153, 500] }, color: true, power_on_behavior: false }),
    ],
});
