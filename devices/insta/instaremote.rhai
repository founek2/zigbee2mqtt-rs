// Insta InstaRemote — Zigbee Light Link wall/handheld transmitter
// Port of the zigbee-herdsman-converters definition (src/devices/insta.ts, "InstaRemote").

device(#{
    zigbee_model: [" Remote"],
    model: "InstaRemote",
    vendor: "Insta",
    description: "Zigbee Light Link wall/handheld transmitter",
    white_label: [
        #{ vendor: "Gira", model: "2430-100" },
        #{ vendor: "Gira", model: "2435-10" },
        #{ vendor: "Jung", model: "ZLLCD5004M" },
        #{ vendor: "Jung", model: "ZLLLS5004M" },
        #{ vendor: "Jung", model: "ZLLA5004M" },
        #{ vendor: "Jung", model: "ZLLHS4" },
    ],
    ota: true,

    exposes: [
        e::action(["select_0", "select_1", "select_2", "select_3", "select_4", "select_5", "on", "off", "down", "up", "stop"]),
    ],

    from_zigbee: [fz::command_recall(), fz::command_on(), fz::command_off_with_effect(), fz::command_step(), fz::command_step(), fz::command_stop()],
});
