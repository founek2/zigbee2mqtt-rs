// easyiot ZB-SW08 — Zigbee 8-channel relay
// Port of the zigbee-herdsman-converters definition (src/devices/easyiot.ts, "ZB-SW08").

device(#{
    fingerprint: [
        #{ model_id: "ZB-SW08", manufacturer_name: "easyiot" },
    ],
    model: "ZB-SW08",
    vendor: "easyiot",
    description: "Zigbee 8-channel relay",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4], ["l5", 5], ["l6", 6], ["l7", 7], ["l8", 8]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3", "l4", "l5", "l6", "l7", "l8"], configure_reporting: false, power_on_behavior: false }),
    ],
});
