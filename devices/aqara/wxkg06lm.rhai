// Aqara WXKG06LM — Wireless remote switch D1 (single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.remote.b186acn02").
// configure binds genOnOff and genPowerCfg in one try/catch (it fails on some devices that work
// anyway, zigbee2mqtt#9136); here each bind is optional on its own.

device(#{
    zigbee_model: ["lumi.remote.b186acn02"],
    model: "WXKG06LM",
    vendor: "Aqara",
    description: "Wireless remote switch D1 (single rocker)",

    exposes: [e::battery(), e::action(["single", "double", "hold"]), e::battery_voltage()],

    from_zigbee: [
        lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
        lumi::fz_action(),
        lumi::action_multistate(),
    ],

    extend: [quirk_checkin_interval("1_HOUR"), lumi::prevent_reset()],

    configure: [
        zcl::optional(zcl::bind("genOnOff", #{ endpoint: 1 })),
        zcl::optional(zcl::bind("genPowerCfg", #{ endpoint: 1 })),
    ],
});
