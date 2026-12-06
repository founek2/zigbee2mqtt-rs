// Moes ZT-B-EU2 — Scene remote with 2 keys
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZT-B-EU2").
// The commands of the custom cluster genOnOff (tuyaCountdown, tuyaAction2, tuyaAction) are left out: nothing in the definition uses them.

device(#{
    fingerprint: [
        #{ model_id: "TS0042", manufacturer_name: "_TZ3000_5e235jpa" },
    ],
    model: "ZT-B-EU2",
    vendor: "Moes",
    description: "Scene remote with 2 keys",
    endpoints: #{  },

    exposes: [
        e::battery(),
        e::action(["1_single", "1_double", "1_hold", "2_single", "2_double", "2_hold"]),
    ],

    from_zigbee: [tuya::fz_on_off_action(), fz::battery()],

    extend: [
        custom_cluster("genOnOff", 6, #{ "tuyaBacklightSwitch": #{ id: 20480, type: 48 }, "tuyaBacklightMode": #{ id: 32769, type: 48 }, "moesStartUpOnOff": #{ id: 32770, type: 48 }, "tuyaOperationMode": #{ id: 32772, type: 48 } }),
        without_to_zigbee(tuya::datapoints([
            [1, "action", #{ lookup: #{ "1_single": 0, "1_double": 1, "1_hold": 2 } }],
            [2, "action", #{ lookup: #{ "2_single": 0, "2_double": 1, "2_hold": 2 } }],
        ])),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
