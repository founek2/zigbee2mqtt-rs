// ROBB ROB_200-014-0 — Zigbee AC phase-cut rotary dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-014-0").

device(#{
    zigbee_model: ["ROB_200-014-0"],
    model: "ROB_200-014-0",
    vendor: "ROBB",
    description: "Zigbee AC phase-cut rotary dimmer",
    white_label: [
        #{ vendor: "YPHIX", model: "50208695" },
        #{ vendor: "Samotech", model: "SM311" },
    ],

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
    ],
});
