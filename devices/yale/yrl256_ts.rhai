// Yale YRL256 TS — Assure lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRL256 TS").

device(#{
    zigbee_model: ["YRL256 TS"],
    model: "YRL256 TS",
    vendor: "Yale",
    description: "Assure lock",

    extend: [
        battery(),
        lock(#{ pin_code_count: 250 }),
    ],
});
