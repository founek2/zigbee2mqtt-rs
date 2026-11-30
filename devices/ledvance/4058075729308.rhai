// LEDVANCE 4058075729308 — SMART+ Plug EU (Outdoor)
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729308").

device(#{
    zigbee_model: ["PLUG OUTDOOR EU T", "Plug Value"],
    model: "4058075729308",
    vendor: "LEDVANCE",
    description: "SMART+ Plug EU (Outdoor)",
    ota: true,

    extend: [
        on_off(#{ configure_reporting: true, power_on_behavior: false }),
    ],
});
