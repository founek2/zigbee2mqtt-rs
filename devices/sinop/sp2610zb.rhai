// Sinopé SP2610ZB — Zigbee smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/sinope.ts, "SP2610ZB").

device(#{
    zigbee_model: ["SP2610ZB"],
    model: "SP2610ZB",
    vendor: "Sinopé",
    description: "Zigbee smart plug",

    extend: [
        on_off(),
        electricity_meter(#{ energy: #{ divisor: 1000, multiplier: 1 } }),
    ],
});
