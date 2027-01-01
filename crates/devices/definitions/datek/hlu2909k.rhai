// Datek HLU2909K — APEX smart plug 16A
// Port of the zigbee-herdsman-converters definition (src/devices/datek.ts, "HLU2909K").

device(#{
    zigbee_model: ["PoP"],
    model: "HLU2909K",
    vendor: "Datek",
    description: "APEX smart plug 16A",
    version: "0.0.1",
    ota: true,

    extend: [
        electricity_meter(#{ cluster: "electrical", power: #{ min: 5, max: "1_HOUR", change: 1 } }),
        on_off(),
        temperature(),
    ],
});
