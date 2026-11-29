// SONOFF S31ZB — Zigbee smart plug (US version)
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["S31 Lite zb"],
    model: "S31ZB",
    vendor: "SONOFF",
    description: "Zigbee smart plug (US version)",
    extend: [on_off(#{ power_on_behavior: false, skip_duplicate_transaction: true, configure_reporting: false })],
    // Device does not support configureReporting for onOff, therefore just bind here
    // (Koenkk/zigbee2mqtt#20618).
    configure: [zcl::bind("genOnOff", #{ endpoint: 1 })],
});
