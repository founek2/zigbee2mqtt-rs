// Tuya TS0215A_sos — SOS button
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0215A_sos").

device(#{
    fingerprint: [
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_4fsgukof" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_wr2ucaj9" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_zsh6uat3" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_tj4pwzzm" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_2izubafb" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_pkfazisv" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_0dumfk2z" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_ssp0maqm" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_p3fph1go" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_9r5jaajv" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_nxdziqzc" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_irwuzilv" },
        #{ model_id: "TS0215A", manufacturer_name: "_TZ3000_gjiggmio" },
    ],
    model: "TS0215A_sos",
    vendor: "Tuya",
    description: "SOS button",
    white_label: [
        #{ vendor: "Tuya", model: "BT400B", description: "Zigbee Panic Button", fingerprint: [#{ manufacturer_name: "_TZ3000_0dumfk2z" }] },
        #{ vendor: "Woox", model: "R7052", description: "Smart SOS button", fingerprint: [#{ manufacturer_name: "_TZ3000_ssp0maqm" }] },
        #{ vendor: "Nedis", model: "ZBPB10BK", description: "Smart Zigbee SOS / Panic Button", fingerprint: [#{ manufacturer_name: "_TZ3000_irwuzilv" }] },
    ],

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::action(["emergency"]),
    ],

    from_zigbee: [fz::command_emergency(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genTime", #{ endpoint: 1 }),
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("ssIasAce", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
