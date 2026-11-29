// SONOFF Dongle-PMG24 — Zigbee Dongle Plus MG24 (EFR32MG24) with router firmware
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["Dongle-PMG24_ZBRouter"],
    model: "Dongle-PMG24",
    vendor: "SONOFF",
    description: "Zigbee Dongle Plus MG24 (EFR32MG24) with router firmware",
    from_zigbee: [fz::linkquality_from_basic()],
    to_zigbee: [],
    exposes: [],
});
