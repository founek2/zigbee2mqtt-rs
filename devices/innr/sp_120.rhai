// Innr SP 120 — Smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "SP 120").

device(#{
    zigbee_model: ["SP 120"],
    model: "SP 120",
    vendor: "Innr",
    description: "Smart plug",
    ota: true,

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(#{ current: #{ divisor: 1000 }, voltage: #{ divisor: 1 }, power: #{ divisor: 1 }, energy: #{ divisor: 100 } }),
    ],
});
