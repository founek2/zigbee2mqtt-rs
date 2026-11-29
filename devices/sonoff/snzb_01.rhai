// SONOFF SNZB-01 — Wireless button
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["WB01", "WB-01", "SNZB-01", "CK-TLSR8656-SS5-01(7000)"],
    model: "SNZB-01",
    vendor: "SONOFF",
    description: "Wireless button",
    white_label: [
        #{ vendor: "eWeLink", model: "SNZB-01_eWeLink", fingerprint: [#{ model_id: "SNZB-01", manufacturer_name: "eWeLink" }] },
        #{ vendor: "eWeLink", model: "CK-TLSR8656-SS5-01(7000)", fingerprint: [#{ model_id: "CK-TLSR8656-SS5-01(7000)", manufacturer_name: "eWeLink" }] },
    ],
    extend: [sonoff::ewelink_battery()],
    exposes: [e::action(["single", "double", "long"])],
    from_zigbee: [fz::ewelink_action()],
    to_zigbee: [],
    configure: [zcl::bind("genOnOff", #{ endpoint: 1 })],
});
