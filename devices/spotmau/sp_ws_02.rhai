// Spotmau SP-WS-02 — Smart wall switch - Socket
// Port of the zigbee-herdsman-converters definition (src/devices/spotmau.ts, "SP-WS-02").

device(#{
    zigbee_model: ["1719SP-WS-02"],
    model: "SP-WS-02",
    vendor: "Spotmau",
    description: "Smart wall switch - Socket",
    endpoints: #{ "default": 16 },

    extend: [
        on_off(),
    ],
});
