// ROBB smarrt ROB_200-026-1 — 2-gang in-wall switch with metering
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-026-1").

device(#{
    zigbee_model: ["ROB_200-026-1"],
    model: "ROB_200-026-1",
    vendor: "ROBB smarrt",
    description: "2-gang in-wall switch with metering",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        on_off(#{ power_on_behavior: true, endpoint_names: ["1", "2"] }),
        electricity_meter(),
    ],
});
