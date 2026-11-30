// Nue / 3A HGZB-045 — Smart 4 key scene wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-045").

device(#{
    zigbee_model: ["FB56+ZSN08KJ2.3", "FEB56-ZSN26YS1.3"],
    model: "HGZB-045",
    vendor: "Nue / 3A",
    description: "Smart 4 key scene wall switch",

    exposes: [
        e::action(["recall_*"]),
        e::switch_(),
    ],

    from_zigbee: [fz::command_recall()],
    to_zigbee: [tz::on_off()],
});
