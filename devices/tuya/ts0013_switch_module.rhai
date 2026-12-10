// Tuya TS0013_switch_module — 3 gang switch module - (without neutral)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0013_switch_module").

device(#{
    fingerprint: [
        #{ model_id: "TS0013", manufacturer_name: "_TZ3000_ypgri8yz" },
        #{ model_id: "TS0013", manufacturer_name: "_TZ3000_sznawwyw" },
        #{ model_id: "TS0013", manufacturer_name: "_TZ3000_avotanj3" },
        #{ model_id: "TS0013", manufacturer_name: "_TZ3000_t7ugva7q" },
    ],
    model: "TS0013_switch_module",
    vendor: "Tuya",
    description: "3 gang switch module - (without neutral)",
    white_label: [
        #{ vendor: "AVATTO", model: "3gang N-ZLWSM01" },
        #{ vendor: "AVATTO", model: "LZWSM16-3", description: "3 gang switch module - (without neutral)", fingerprint: [#{ manufacturer_name: "_TZ3000_sznawwyw" }, #{ manufacturer_name: "_TZ3000_avotanj3" }] },
        #{ vendor: "Girier", model: "ZB08", description: "3 Channel Switch Module-L - (No Neutral Wire)", fingerprint: [#{ manufacturer_name: "_TZ3000_ypgri8yz" }, #{ manufacturer_name: "_TZ3000_t7ugva7q" }] },
    ],
    endpoints: #{ left: 1, center: 2, right: 3 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, on_off_countdown: true, endpoints: ["left", "center", "right"] }),
        force_power_source("Mains (single phase)"),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::attempt([
            zcl::bind("genOnOff", #{ endpoint: 1 }),
            zcl::bind("genOnOff", #{ endpoint: 2 }),
            zcl::bind("genOnOff", #{ endpoint: 3 }),
        ]),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
