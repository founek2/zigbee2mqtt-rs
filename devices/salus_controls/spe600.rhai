// Salus Controls SPE600 — Smart plug (EU socket)
// Port of the zigbee-herdsman-converters definition (src/devices/salus_controls.ts, "SPE600").

device(#{
    zigbee_model: ["SPE600"],
    model: "SPE600",
    vendor: "Salus Controls",
    description: "Smart plug (EU socket)",
    ota: true,

    extend: [
        on_off(),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
