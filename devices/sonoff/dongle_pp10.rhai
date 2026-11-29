// SONOFF Dongle-PP10 — Dongle Plus CC2674P10 (CC2674P10) with router firmware
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["Dongle-PP10"],
    model: "Dongle-PP10",
    vendor: "SONOFF",
    description: "Dongle Plus CC2674P10 (CC2674P10) with router firmware",
    from_zigbee: [fz::linkquality_from_basic()],
    to_zigbee: [],
    exposes: [],
    extend: [force_power_source("Mains (single phase)")],
});
