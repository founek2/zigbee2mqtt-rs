// Spotmau SP-PS2-02 — Smart wall switch - 2 gang
// Port of the zigbee-herdsman-converters definition (src/devices/spotmau.ts, "SP-PS2-02").

device(#{
    zigbee_model: ["1719SP-PS2-02"],
    model: "SP-PS2-02",
    vendor: "Spotmau",
    description: "Smart wall switch - 2 gang",

    extend: [
        device_endpoints(#{ endpoints: [["left", 16], ["right", 17]] }),
        on_off(#{ endpoint_names: ["left", "right"] }),
    ],
});
