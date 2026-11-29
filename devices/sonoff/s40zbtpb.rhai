// SONOFF S40ZBTPB — 15A Zigbee smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["S40LITE"],
    model: "S40ZBTPB",
    vendor: "SONOFF",
    description: "15A Zigbee smart plug",
    ota: true,
    extend: [on_off(#{ power_on_behavior: false, skip_duplicate_transaction: true })],
});
