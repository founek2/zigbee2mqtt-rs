// WETEN 1GNNTS — 1 gang no neutral touch wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/weten.ts, "1GNNTS").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_wrhhi5h2" },
    ],
    model: "1GNNTS",
    vendor: "WETEN",
    description: "1 gang no neutral touch wall switch",

    extend: [
        on_off(),
    ],
});
