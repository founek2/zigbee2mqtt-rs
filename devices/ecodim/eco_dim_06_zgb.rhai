// EcoDim ECO-DIM.06-ZGB — Plug in dimmer Zigbee, Phase cut-off(Trailing Edge R,C)
// Port of the zigbee-herdsman-converters definition (src/devices/ecodim.ts, "ECO-DIM.06-ZGB").

device(#{
    zigbee_model: ["eco-dim06-zigbee"],
    model: "ECO-DIM.06-ZGB",
    vendor: "EcoDim",
    description: "Plug in dimmer Zigbee, Phase cut-off(Trailing Edge R,C)",
    ota: true,

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
