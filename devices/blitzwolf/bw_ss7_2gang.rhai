// BlitzWolf BW-SS7_2gang — Zigbee 3.0 smart light switch module 2 gang
// Port of the zigbee-herdsman-converters definition (src/devices/blitzwolf.ts, "BW-SS7_2gang").

device(#{
    fingerprint: [
        #{ model_id: "TS0003", manufacturer_name: "_TYZB01_digziiav" },
    ],
    model: "BW-SS7_2gang",
    vendor: "BlitzWolf",
    description: "Zigbee 3.0 smart light switch module 2 gang",
    to_zigbee: [tz::TYZB01_on_off()],

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        on_off(#{ endpoint_names: ["l1", "l2"] }),
    ],
});
