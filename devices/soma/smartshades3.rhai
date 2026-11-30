// SOMA SmartShades3 — Smart shades 3
// Port of the zigbee-herdsman-converters definition (src/devices/soma.ts, "SmartShades3").

device(#{
    zigbee_model: ["SmartShades3"],
    model: "SmartShades3",
    vendor: "SOMA",
    description: "Smart shades 3",

    extend: [
        battery(),
        window_covering(#{ controls: ["lift"] }),
    ],
});
