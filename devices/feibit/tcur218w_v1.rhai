// Feibit TCUR218W-V1 — Dual Track Curtain Panel
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "TCUR218W-V1").

device(#{
    zigbee_model: ["FB56+CUR18SB2.0"],
    model: "TCUR218W-V1",
    vendor: "Feibit",
    description: "Dual Track Curtain Panel",

    extend: [
        device_endpoints(#{ endpoints: [["top", 15], ["bottom", 14]] }),
        identify(),
        window_covering(#{ controls: ["lift", "tilt"], endpoint_names: ["top", "bottom"] }),
    ],
});
