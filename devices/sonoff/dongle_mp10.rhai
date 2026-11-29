// SONOFF Dongle-MP10 — Dongle Max CC2674P10 (CC2674P10) with router firmware
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["Dongle-MP10_ZBRouter"],
    model: "Dongle-MP10",
    vendor: "SONOFF",
    description: "Dongle Max CC2674P10 (CC2674P10) with router firmware",
    from_zigbee: [fz::linkquality_from_basic()],
    to_zigbee: [],
    exposes: [],
    extend: [force_power_source("Mains (single phase)")],
});
