// Feibit SSS401ZB — Smart 4 key scene wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "SSS401ZB").

device(#{
    zigbee_model: ["FB56+ZSN08KJ2.2"],
    model: "SSS401ZB",
    vendor: "Feibit",
    description: "Smart 4 key scene wall switch",

    exposes: [
        e::action(["recall_*"]),
        e::switch_(),
    ],

    from_zigbee: [fz::command_recall()],
    to_zigbee: [tz::on_off()],
});
