// Nue / 3A HGZB-02S — Smart 2 key scene wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-02S").

device(#{
    zigbee_model: ["FTB56+ZSN16HG1.0"],
    model: "HGZB-02S",
    vendor: "Nue / 3A",
    description: "Smart 2 key scene wall switch",

    exposes: [
        e::action(["recall_*"]),
        e::switch_(),
    ],

    from_zigbee: [fz::command_recall()],
    to_zigbee: [tz::on_off()],
});
