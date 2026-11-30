// Nue / 3A HGZB-1S — Smart 1 key scene wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-1S").

device(#{
    zigbee_model: ["FTB56+ZSN15HG1.0"],
    model: "HGZB-1S",
    vendor: "Nue / 3A",
    description: "Smart 1 key scene wall switch",

    exposes: [
        e::action(["recall_*"]),
        e::switch_(),
    ],

    from_zigbee: [fz::command_recall()],
    to_zigbee: [tz::on_off()],
});
