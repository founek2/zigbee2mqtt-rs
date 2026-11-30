// IKEA E2435-NA — TOFSMYGGA 2-gang outdoor plug (Matter)
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E2435-NA").

device(#{
    zigbee_model: ["TOFSMYGGA plug outdoor"],
    model: "E2435-NA",
    vendor: "IKEA",
    description: "TOFSMYGGA 2-gang outdoor plug (Matter)",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        on_off(#{ endpoint_names: ["1", "2"] }),
        identify(),
    ],
});
