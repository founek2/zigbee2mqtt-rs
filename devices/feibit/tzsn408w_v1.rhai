// Feibit TZSN408W-V1 — Four-Gang Scene Switch
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "TZSN408W-V1").

device(#{
    zigbee_model: ["FB56+ZSN08KJ2.6"],
    model: "TZSN408W-V1",
    vendor: "Feibit",
    description: "Four-Gang Scene Switch",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4]] }),
        commands_on_off(#{ endpoint_names: ["1", "2", "3", "4"] }),
    ],
});
