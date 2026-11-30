// Nue / 3A HGZB-04D / HGZB-4D-UK — Smart dimmer wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-04D / HGZB-4D-UK").

device(#{
    zigbee_model: ["FB56+ZSC05HG1.0", "FNB56-ZBW01LX1.2", "LXN60-DS27LX1.3"],
    model: "HGZB-04D / HGZB-4D-UK",
    vendor: "Nue / 3A",
    description: "Smart dimmer wall switch",
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG9001K8-DIM" },
    ],

    extend: [
        light(#{ effect: false, configure_reporting: true }),
    ],
});
