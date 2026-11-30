// Innr SP 234 — Smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "SP 234").

device(#{
    zigbee_model: ["SP 234"],
    model: "SP 234",
    vendor: "Innr",
    description: "Smart plug",
    ota: true,

    extend: [
        on_off(),
        electricity_meter(#{ current: #{ divisor: 1000 }, voltage: #{ divisor: 1 }, power: #{ divisor: 1 }, energy: #{ divisor: 100 } }),
    ],
});
