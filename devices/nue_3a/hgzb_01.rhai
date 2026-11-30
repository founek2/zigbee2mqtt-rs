// Nue / 3A HGZB-01 — Smart Zigbee 3.0 light controller
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-01").

device(#{
    zigbee_model: ["LXN59-1S7LX1.0"],
    model: "HGZB-01",
    vendor: "Nue / 3A",
    description: "Smart Zigbee 3.0 light controller",
    white_label: [
        #{ vendor: "Zemismart", model: "ZW-EU-01", description: "Smart light relay - 1 gang" },
        #{ vendor: "Moes", model: "ZK-CH-2U", description: "Plug with 2 USB ports" },
    ],

    extend: [
        on_off(#{ power_on_behavior: false }),
        force_power_source("Mains (single phase)"),
    ],
});
