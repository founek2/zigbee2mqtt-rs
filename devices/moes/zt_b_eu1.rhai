// Moes ZT-B-EU1 — Scene remote with 1 key
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZT-B-EU1").
// The commands of the custom cluster genOnOff (tuyaCountdown, tuyaAction2, tuyaAction) are left out: nothing in the definition uses them.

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
        custom_cluster("genOnOff", 6, #{ "tuyaBacklightSwitch": #{ id: 20480, type: 48 }, "tuyaBacklightMode": #{ id: 32769, type: 48 }, "moesStartUpOnOff": #{ id: 32770, type: 48 }, "tuyaOperationMode": #{ id: 32772, type: 48 } }),
        without_to_zigbee(tuya::datapoints([
            [1, "action", #{ lookup: #{ "single": 0, "double": 1, "hold": 2 } }],
        ])),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
