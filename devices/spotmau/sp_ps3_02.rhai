// Spotmau SP-PS3-02 — Smart wall switch - 3 gang
// Port of the zigbee-herdsman-converters definition (src/devices/spotmau.ts, "SP-PS3-02").

device(#{
    zigbee_model: ["1719SP-PS3-02"],
    model: "SP-PS3-02",
    vendor: "Spotmau",
    description: "Smart wall switch - 3 gang",

    extend: [
        device_endpoints(#{ endpoints: [["left", 16], ["center", 17], ["right", 18]] }),
        on_off(#{ endpoint_names: ["left", "center", "right"] }),
    ],
});
