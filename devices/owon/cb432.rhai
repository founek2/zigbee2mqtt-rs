// OWON CB432 — 32A/63A power circuit breaker
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "CB432").

device(#{
    zigbee_model: ["CB432"],
    model: "CB432",
    vendor: "OWON",
    description: "32A/63A power circuit breaker",

    extend: [
        on_off(),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
