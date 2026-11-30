// Lonsonho QS-Zigbee-D02-TRIAC-2C-LN — 2 gang smart dimmer switch module with neutral
// Port of the zigbee-herdsman-converters definition (src/devices/lonsonho.ts, "QS-Zigbee-D02-TRIAC-2C-LN").

device(#{
    fingerprint: [
        #{ model_id: "TS110F", manufacturer_name: "_TYZB01_v8gtiaed" },
    ],
    model: "QS-Zigbee-D02-TRIAC-2C-LN",
    vendor: "Lonsonho",
    description: "2 gang smart dimmer switch module with neutral",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        tuya::light(#{ min_brightness: "attribute", endpoint_names: ["l1", "l2"] }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 2 }),
    ],
});
