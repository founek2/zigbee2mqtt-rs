// SONOFF Dongle-M — Dongle Max MG24 (EFR32MG24) with router firmware
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["Dongle-M_ZBRouter"],
    model: "Dongle-M",
    vendor: "SONOFF",
    description: "Dongle Max MG24 (EFR32MG24) with router firmware",
    from_zigbee: [fz::linkquality_from_basic()],
    to_zigbee: [],
    exposes: [],
    extend: [force_power_source("Mains (single phase)")],
});
