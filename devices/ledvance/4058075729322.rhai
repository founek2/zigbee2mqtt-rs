// LEDVANCE 4058075729322 — SMART+ Compact Outdoor Plug EU
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729322").

device(#{
    zigbee_model: ["PLUG COMPACT EU T"],
    model: "4058075729322",
    vendor: "LEDVANCE",
    description: "SMART+ Compact Outdoor Plug EU",
    ota: true,

    extend: [
        on_off(#{ configure_reporting: true }),
    ],
});
