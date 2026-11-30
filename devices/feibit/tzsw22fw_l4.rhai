// Feibit TZSW22FW-L4 — Smart light switch - 2 gang
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "TZSW22FW-L4").

device(#{
    zigbee_model: ["FZB56+ZSW2FYM1.1"],
    model: "TZSW22FW-L4",
    vendor: "Feibit",
    description: "Smart light switch - 2 gang",

    extend: [
        device_endpoints(#{ endpoints: [["top", 16], ["bottom", 17]] }),
        on_off(#{ endpoint_names: ["top", "bottom"] }),
    ],
});
