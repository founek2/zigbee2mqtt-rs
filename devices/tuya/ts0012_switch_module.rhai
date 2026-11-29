// Tuya TS0012_switch_module — 2 gang switch module - (without neutral)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0012_switch_module").

device(#{
    fingerprint: [
        #{ model_id: "TS0012", manufacturer_name: "_TZ3000_jl7qyupf" },
        #{ model_id: "TS0012", manufacturer_name: "_TZ3000_nPGIPl5D" },
        #{ model_id: "TS0012", manufacturer_name: "_TZ3000_kpatq5pq" },
        #{ model_id: "TS0012", manufacturer_name: "_TZ3000_ljhbw1c9" },
        #{ model_id: "TS0012", manufacturer_name: "_TZ3000_4zf0crgo" },
    ],
    model: "TS0012_switch_module",
    vendor: "Tuya",
    description: "2 gang switch module - (without neutral)",
    white_label: [
        #{ vendor: "AVATTO", model: "2gang N-ZLWSM01" },
        #{ vendor: "AVATTO", model: "LZWSM16-2", description: "2 gang switch module - (without neutral)", fingerprint: [#{ manufacturer_name: "_TZ3000_kpatq5pq" }, #{ manufacturer_name: "_TZ3000_ljhbw1c9" }] },
    ],
    endpoints: #{ left: 1, right: 2 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, on_off_countdown: true, endpoints: ["left", "right"] }),
        force_power_source("Mains (single phase)"),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
