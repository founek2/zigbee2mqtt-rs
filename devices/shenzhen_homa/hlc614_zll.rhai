// Shenzhen Homa HLC614-ZLL — 3 channel relay module
// Port of the zigbee-herdsman-converters definition (src/devices/shenzhen_homa.ts, "HLC614-ZLL").

device(#{
    zigbee_model: ["HOMA1005"],
    model: "HLC614-ZLL",
    vendor: "Shenzhen Homa",
    description: "3 channel relay module",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3"] }),
    ],
});
