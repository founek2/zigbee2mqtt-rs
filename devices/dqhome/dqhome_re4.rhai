// DQHOME dqhome.re4 — DQSmart Switch 4 Gang
// Port of the zigbee-herdsman-converters definition (src/devices/dqsmart.ts, "dqhome.re4").

device(#{
    zigbee_model: ["dqhome.re4"],
    model: "dqhome.re4",
    vendor: "DQHOME",
    description: "DQSmart Switch 4 Gang",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["l1", "l2", "l3", "l4"] }),
    ],
});
