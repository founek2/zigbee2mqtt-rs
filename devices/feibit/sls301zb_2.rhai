// Feibit SLS301ZB_2 — Smart light switch - 2 gang
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "SLS301ZB_2").

device(#{
    zigbee_model: ["FB56+ZSW1HKJ2.2", "FB56+ZSW1HKJ1.1"],
    model: "SLS301ZB_2",
    vendor: "Feibit",
    description: "Smart light switch - 2 gang",

    extend: [
        device_endpoints(#{ endpoints: [["left", 16], ["right", 17]] }),
        on_off(#{ endpoint_names: ["left", "right"] }),
    ],
});
