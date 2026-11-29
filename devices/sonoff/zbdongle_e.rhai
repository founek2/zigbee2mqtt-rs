// SONOFF ZBDongle-E — Sonoff Zigbee 3.0 USB Dongle Plus (EFR32MG21) with router firmware
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).
// fzLocal.router_config computes light_indicator_level but never returns it (herdsman bug),
// so the indicator level is never published; kept as is.

device(#{
    zigbee_model: ["DONGLE-E_R"],
    model: "ZBDongle-E",
    vendor: "SONOFF",
    description: "Sonoff Zigbee 3.0 USB Dongle Plus (EFR32MG21) with router firmware",
    from_zigbee: [
        fz::linkquality_from_basic(),
        #{ cluster: "genLevelCtrl", types: ["attributeReport", "readResponse"], convert: |msg, meta| () },
    ],
    to_zigbee: [],
    exposes: [e::numeric("light_indicator_level", access::STATE).with_description("Brightness of the indicator light").with_access(access::STATE)],
    extend: [force_power_source("Mains (single phase)")],
});
