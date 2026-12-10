// Tuya TS0215A_remote — Security remote control
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0215A_remote").

device(#{
    fingerprint: [
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_p6ju8myv" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_0zrccfgx" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_fsiepnrh" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_ug1vtuzn" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_eo3dttwe" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_jwcixnrz" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_u2bbagu4" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_8utxxtzr" },
    ],
    model: "TS0215A_remote",
    vendor: "Tuya",
    description: "Security remote control",
    white_label: [
        #{ vendor: "Woox", model: "R7054" },
        #{ vendor: "Nedis", model: "ZBRC10WT" },
    ],

    exposes: [
        e::battery(),
        e::action(["disarm", "arm_day_zones", "arm_night_zones", "arm_all_zones", "exit_delay", "emergency"]),
    ],

    from_zigbee: [fz::command_arm(), fz::command_emergency(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genTime", #{ endpoint: 1 }),
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("ssIasAce", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
    ],
});
