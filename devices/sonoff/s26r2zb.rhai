// SONOFF S26R2ZB — Zigbee smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["S26R2ZB"],
    model: "S26R2ZB",
    vendor: "SONOFF",
    description: "Zigbee smart plug",
    extend: [on_off(#{ power_on_behavior: false })],
});
