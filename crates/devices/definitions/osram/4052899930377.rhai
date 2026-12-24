// OSRAM 4052899930377 — Lightify pro push button controller (PBC)
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "4052899930377").

device(#{
    zigbee_model: ["PBC"],
    model: "4052899930377",
    vendor: "OSRAM",
    description: "Lightify pro push button controller (PBC)",
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4 },
    multi_endpoint: true,

    exposes: [
        e::action(["hold", "release", "toggle"]).with_endpoint("l1"),
        e::action(["hold", "release", "toggle"]).with_endpoint("l2"),
        e::action(["hold", "release", "toggle"]).with_endpoint("l3"),
        e::action(["hold", "release", "toggle"]).with_endpoint("l4"),
    ],

    from_zigbee: [
        // ledvanceFz.pbc_level_to_action
        #{ cluster: "genLevelCtrl", types: ["commandMoveWithOnOff", "commandStopWithOnOff", "commandMove", "commandStop", "commandMoveToLevelWithOnOff"],
           convert: |msg, meta| {
               if already_processed(msg, meta) { return (); }
               let action = switch msg.type {
                   "commandMoveWithOnOff" | "commandMove" => "hold",
                   "commandStopWithOnOff" | "commandStop" => "release",
                   _ => "toggle",
               };
               let result = #{};
               result[postfix_with_endpoint_name("action", msg, meta)] = action;
               result
           } },
    ],

    configure: [
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 2 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 3 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 4 }),
    ],
});
