// ELKO EKO05806 — ELKO ESH 316 Endevender RF
// Port of the zigbee-herdsman-converters definition (src/devices/elko.ts, "EKO05806").

device(#{
    zigbee_model: ["ElkoDimmerRemoteZHA"],
    model: "EKO05806",
    vendor: "ELKO",
    description: "ELKO ESH 316 Endevender RF",

    exposes: [
        e::action(["toggle", "brightness_step_up", "brightness_step_down"]),
    ],

    from_zigbee: [fz::command_toggle(), fz::command_step()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
