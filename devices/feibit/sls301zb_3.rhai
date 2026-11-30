// Feibit SLS301ZB_3 — Smart light switch - 3 gang
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "SLS301ZB_3").

device(#{
    zigbee_model: ["FB56+ZSW1IKJ2.2", "FB56+ZSW1IKJ1.1"],
    model: "SLS301ZB_3",
    vendor: "Feibit",
    description: "Smart light switch - 3 gang",

    extend: [
        device_endpoints(#{ endpoints: [["left", 16], ["center", 17], ["right", 18]] }),
        on_off(#{ endpoint_names: ["left", "center", "right"] }),
    ],
});
