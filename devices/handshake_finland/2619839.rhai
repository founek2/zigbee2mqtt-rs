// Handshake Finland 2619839 — 2 gang smart push dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/handshake_finland.ts, "2619839").

device(#{
    zigbee_model: ["AGGE Zigbee 2 gang smart push dimmer"],
    model: "2619839",
    vendor: "Handshake Finland",
    description: "2 gang smart push dimmer",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        light(#{ endpoint_names: ["l1", "l2"], configure_reporting: true }),
    ],
});
