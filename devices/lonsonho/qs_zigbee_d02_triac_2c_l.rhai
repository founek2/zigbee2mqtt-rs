// Lonsonho QS-Zigbee-D02-TRIAC-2C-L — 2 gang smart dimmer switch module without neutral
// Port of the zigbee-herdsman-converters definition (src/devices/lonsonho.ts, "QS-Zigbee-D02-TRIAC-2C-L").

device(#{
    fingerprint: [
        #{ model_id: "TS110F", manufacturer_name: "_TZ3000_92chsky7" },
    ],
    model: "QS-Zigbee-D02-TRIAC-2C-L",
    vendor: "Lonsonho",
    description: "2 gang smart dimmer switch module without neutral",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        light(#{ endpoint_names: ["l1", "l2"], configure_reporting: true }),
    ],
});
