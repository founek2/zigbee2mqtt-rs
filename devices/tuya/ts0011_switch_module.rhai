// Tuya TS0011_switch_module — 1 gang switch module - (without neutral)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0011_switch_module").

device(#{
    fingerprint: [
        #{ model_id: "TS0011", manufacturer_name: "_TZ3000_qmi1cfuq" },
        #{ model_id: "TS0011", manufacturer_name: "_TZ3000_txpirhfq" },
        #{ model_id: "TS0011", manufacturer_name: "_TZ3000_ji4araar" },
        #{ model_id: "TS0011", manufacturer_name: "_TZ3000_tw4ztbp4" },
    ],
    model: "TS0011_switch_module",
    vendor: "Tuya",
    description: "1 gang switch module - (without neutral)",
    white_label: [
        #{ vendor: "AVATTO", model: "1gang N-ZLWSM01" },
        #{ vendor: "SMATRUL", model: "TMZ02L-16A-W" },
        #{ vendor: "Aubess", model: "TMZ02L-16A-B" },
        #{ vendor: "HOMMYN", model: "RLZBNN01", description: "1-gang switch module (without Neutral)", fingerprint: [#{ manufacturer_name: "_TZ3000_tw4ztbp4" }] },
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, on_off_countdown: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
