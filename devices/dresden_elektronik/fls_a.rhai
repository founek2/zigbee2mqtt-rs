// Dresden Elektronik FLS-A — Zigbee controller for 1-10V/PWM
// Port of the zigbee-herdsman-converters definition (src/devices/dresden_elektronik.ts, "FLS-A").

device(#{
    zigbee_model: ["FLS-A lp (1-10V)"],
    model: "FLS-A",
    vendor: "Dresden Elektronik",
    description: "Zigbee controller for 1-10V/PWM",
    disable_default_response: true,
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["l1", 11], ["l2", 12], ["l3", 13], ["l4", 14]] }),
        light(#{ endpoint_names: ["l1", "l2", "l3", "l4"] }),
    ],
});
