// SONOFF Dongle-LMG21 — Dongle Lite Zigbee MG21 (EFR32MG21) with router firmware
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["Dongle-LMG21_ZBRouter"],
    model: "Dongle-LMG21",
    vendor: "SONOFF",
    description: "Dongle Lite Zigbee MG21 (EFR32MG21) with router firmware",
    from_zigbee: [fz::linkquality_from_basic()],
    to_zigbee: [],
    exposes: [],
    extend: [force_power_source("Mains (single phase)")],
});
