// Third Reality 3RSB015BZ — Roller shade
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RSB015BZ").

device(#{
    zigbee_model: ["3RSB015BZ"],
    model: "3RSB015BZ",
    vendor: "Third Reality",
    description: "Roller shade",
    ota: true,

    exposes: [
        e::cover().with_position(),
        e::battery(),
    ],

    from_zigbee: [fz::cover_position_tilt(), fz::battery()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt()],

    extend: [
        custom_cluster("3rRollerShadeSpecialCluster", 65521, #{ "infraredOff": #{ id: 0, type: 32, write: true, max: 255 }, "allowBind": #{ id: 32, type: 32, write: true, max: 255 } }, #{ manufacturer_code: 4659 }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        reporting::current_position_lift_percentage(#{ endpoint: 1 }),
        zcl::optional(reporting::battery_percentage_remaining(#{ endpoint: 1 })),
    ],
});
