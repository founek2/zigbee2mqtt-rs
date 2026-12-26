// Espressif Espressif-ZigbeeRangeExtender — ESP32-C6/H2 router
// Port of the zigbee-herdsman-converters definition (src/devices/espressif.ts, "Espressif-ZigbeeRangeExtender").
// Configure reports `zclVersion` hourly, so that the router is seen; only with an endpoint 1
// that has `genBasic`.

device(#{
    fingerprint: [
        #{ model_id: "ZigbeeRangeExtender", manufacturer_name: "Espressif" },
    ],
    model: "Espressif-ZigbeeRangeExtender",
    vendor: "Espressif",
    description: "ESP32-C6/H2 router",

    configure: [
        zcl::computed(|meta| {
            let endpoint = meta.device.get_endpoint(1);
            if endpoint == () || !(0 in endpoint.input_clusters) { return []; }
            [
                zcl::bind("genBasic", #{ endpoint: 1 }),
                zcl::report("genBasic", "zclVersion", 0, 3600, 0, #{ endpoint: 1 }),
            ]
        }),
    ],
});
