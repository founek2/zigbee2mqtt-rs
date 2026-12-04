// Sengled E11-G13 — Element classic (A19)
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E11-G13").

device(#{
    zigbee_model: ["E11-G13"],
    model: "E11-G13",
    vendor: "Sengled",
    description: "Element classic (A19)",
    ota: true,

    extend: [
        force_power_source("Mains (single phase)"),
        light(#{ effect: false, power_on_behavior: false }),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
