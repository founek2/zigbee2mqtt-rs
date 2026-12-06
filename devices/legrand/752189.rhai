// Legrand 752189 — Night/day wireless switch
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "752189").

device(#{
    zigbee_model: ["Remote switch Wake up / Sleep"],
    model: "752189",
    vendor: "Legrand",
    description: "Night/day wireless switch",
    ota: true,

    exposes: [
        e::battery(),
        e::action(["enter", "leave", "sleep", "wakeup", "center"]),
    ],

    from_zigbee: [legrand::fz_scenes(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }), legrand::fz_master_switch_center()],

    extend: [
        legrand::devices_cluster(),
    ],

    configure: [
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
    ],
});
