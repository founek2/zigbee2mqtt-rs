// Spotmau SP-PS1-02 — Smart wall switch - 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/spotmau.ts, "SP-PS1-02").

device(#{
    zigbee_model: ["1719SP-PS1-02"],
    model: "SP-PS1-02",
    vendor: "Spotmau",
    description: "Smart wall switch - 1 gang",
    endpoints: #{ "default": 16 },

    extend: [
        on_off(),
    ],
});
