// Immax 07767L — NEO Smart outdoor button
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07767L").
// The commands of the custom cluster genOnOff (tuyaCountdown, tuyaAction2, tuyaAction) are left out: nothing in the definition uses them.

device(#{
    fingerprint: [
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_krwtzhfd" },
    ],
    model: "07767L",
    vendor: "Immax",
    description: "NEO Smart outdoor button",

    exposes: [
        e::battery(),
        e::action(["single", "double", "hold"]),
    ],

    from_zigbee: [fz::battery(), tuya::fz_on_off_action()],

    extend: [
        custom_cluster("genOnOff", 6, #{ "tuyaBacklightSwitch": #{ id: 20480, type: 48 }, "tuyaBacklightMode": #{ id: 32769, type: 48 }, "moesStartUpOnOff": #{ id: 32770, type: 48 }, "tuyaOperationMode": #{ id: 32772, type: 48 } }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
