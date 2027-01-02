// Envilar 555853 — Zigbee 2 channel dimmer
// Not in zigbee-herdsman-converters 26.139.0. From ZHA's quirk zhaquirks/envilar/envilar_555853.py
// (zha-quirks 2.6.0): the two dimmer channels are endpoints 1 and 2; endpoints 3 and 4 are phantom
// outputs with the same clusters, left out (as for the Samotech SM309-S-2CH).

device(#{
    // by the manufacturer too, as ZHA: a bare number may be another maker's model ID
    fingerprint: [#{ model_id: "555853", manufacturer_name: "ENVILAR" }],
    model: "555853",
    vendor: "Envilar",
    description: "Zigbee 2 channel dimmer",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        light(#{ endpoint_names: ["l1", "l2"] }),
    ],
});
