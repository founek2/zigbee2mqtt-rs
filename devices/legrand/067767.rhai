// Legrand 067767 — Wireless Color Ambiance Switch 067767/68/69 - 077710L
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "067767").

device(#{
    zigbee_model: [" Wireless Color Dimmer\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000"],
    model: "067767",
    vendor: "Legrand",
    description: "Wireless Color Ambiance Switch 067767/68/69 - 077710L",
    ota: true,

    from_zigbee: [fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }), legrand::fz_scenes()],

    extend: [
        battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }),
        commands_on_off(),
        commands_level_ctrl(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genScenes", #{ endpoint: 1 }),
    ],
});
