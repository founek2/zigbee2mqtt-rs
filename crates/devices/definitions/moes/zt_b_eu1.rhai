// Moes ZT-B-EU1 — Scene remote with 1 key
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZT-B-EU1").

device(#{
    fingerprint: [
        #{ model_id: "TS0041", manufacturer_name: "_TZ3000_axpdxqgu" },
    ],
    model: "ZT-B-EU1",
    vendor: "Moes",
    description: "Scene remote with 1 key",
    endpoints: #{  },

    exposes: [
        e::battery(),
        e::action(["single", "double", "hold"]),
    ],

    from_zigbee: [tuya::fz_on_off_action(), fz::battery()],

    extend: [
        custom_cluster("genOnOff", 6, #{ "tuyaBacklightSwitch": #{ id: 20480, type: 48, write: true, max: 255 }, "tuyaBacklightMode": #{ id: 32769, type: 48, write: true, max: 255 }, "moesStartUpOnOff": #{ id: 32770, type: 48, write: true, max: 255 }, "tuyaOperationMode": #{ id: 32772, type: 48, write: true, max: 255 } }, #{ commands: #{ "tuyaCountdown": #{ id: 240, parameters: [#{ "name": "data", "type": 1008 }] }, "tuyaAction2": #{ id: 252, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "tuyaAction": #{ id: 253, parameters: [#{ "name": "value", "type": 32, "max": 255 }, #{ "name": "data", "type": 1008 }] } } }),
        without_to_zigbee(tuya::datapoints([
            [1, "action", #{ lookup: #{ "single": 0, "double": 1, "hold": 2 } }],
        ])),
    ],

    configure: [
        tuya::configure_magic_packet(),
    ],
});
