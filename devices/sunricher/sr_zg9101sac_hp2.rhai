// Sunricher SR-ZG9101SAC-HP2 — Zigbee 2 channel AC phase-cut dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9101SAC-HP2").

device(#{
    fingerprint: [
        #{ model_id: "DIM", manufacturer_name: "Sunricher" },
    ],
    model: "SR-ZG9101SAC-HP2",
    vendor: "Sunricher",
    description: "Zigbee 2 channel AC phase-cut dimmer",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        light(#{ endpoint_names: ["l1", "l2"], configure_reporting: true }),
        sunricher::minimum_pwm(),
    ],
});
