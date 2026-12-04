// VAV VAV-256215-MOD2 — Multifunction relay switch with metering
// Port of the zigbee-herdsman-converters definition (src/devices/vav.ts, "VAV-256215-MOD2").

device(#{
    zigbee_model: ["VAV-256215-MOD2"],
    model: "VAV-256215-MOD2",
    vendor: "VAV",
    description: "Multifunction relay switch with metering",
    ota: true,

    extend: [
        on_off(#{ power_on_behavior: true }),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
