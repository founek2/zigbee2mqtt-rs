// Immax 07767L — NEO Smart outdoor button
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07767L").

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
        custom_cluster("genOnOff", 6, #{ "tuyaBacklightSwitch": #{ id: 20480, type: 48, write: true, max: 255 }, "tuyaBacklightMode": #{ id: 32769, type: 48, write: true, max: 255 }, "moesStartUpOnOff": #{ id: 32770, type: 48, write: true, max: 255 }, "tuyaOperationMode": #{ id: 32772, type: 48, write: true, max: 255 } }, #{ commands: #{ "tuyaCountdown": #{ id: 240, parameters: [#{ "name": "data", "type": 1008 }] }, "tuyaAction2": #{ id: 252, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "tuyaAction": #{ id: 253, parameters: [#{ "name": "value", "type": 32, "max": 255 }, #{ "name": "data", "type": 1008 }] } } }),
    ],

    configure: [
        tuya::configure_magic_packet(),
    ],
});
