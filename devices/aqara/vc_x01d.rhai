// Aqara VC-X01D — Valve controller T1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.valve.agl001").

device(#{
    zigbee_model: ["lumi.valve.agl001"],
    model: "VC-X01D",
    vendor: "Aqara",
    description: "Valve controller T1",
    ota: true,

    extend: [
        lumi::zigbee_ota(),
        on_off(#{ power_on_behavior: false }),
        battery(#{ dont_divide_percentage: true }),
    ],
});
