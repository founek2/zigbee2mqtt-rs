// easyiot ZB-PSW04 — Zigbee 4-channel relay
// Port of the zigbee-herdsman-converters definition (src/devices/easyiot.ts, "ZB-PSW04").

device(#{
    fingerprint: [
        #{ model_id: "ZB-PSW04", manufacturer_name: "easyiot" },
    ],
    model: "ZB-PSW04",
    vendor: "easyiot",
    description: "Zigbee 4-channel relay",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3", "l4"], configure_reporting: false, power_on_behavior: false }),
    ],
});
