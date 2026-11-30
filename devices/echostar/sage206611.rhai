// EchoStar SAGE206611 — SAGE by Hughes single gang light switch
// Port of the zigbee-herdsman-converters definition (src/devices/echostar.ts, "SAGE206611").

device(#{
    zigbee_model: [" Switch"],
    model: "SAGE206611",
    vendor: "EchoStar",
    description: "SAGE by Hughes single gang light switch",

    exposes: [
        e::action(["on", "off"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off()],
});
