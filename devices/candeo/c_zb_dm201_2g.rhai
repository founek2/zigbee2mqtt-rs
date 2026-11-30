// Candeo C-ZB-DM201-2G — Zigbee 2 gang dimmer module
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-DM201-2G").

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-DM201-2G" },
    ],
    model: "C-ZB-DM201-2G",
    vendor: "Candeo",
    description: "Zigbee 2 gang dimmer module",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        light(#{ endpoint_names: ["l1", "l2"], configure_reporting: true, level_reporting_config: #{ min: 1, max: 3600, change: 1 }, level_config: #{ features: ["on_level", "current_level_startup"] }, power_on_behavior: true, effect: false }),
    ],
});
