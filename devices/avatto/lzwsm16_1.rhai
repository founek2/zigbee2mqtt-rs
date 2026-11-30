// AVATTO LZWSM16-1 — 1 gang switch module - (without neutral)
// Port of the zigbee-herdsman-converters definition (src/devices/avatto.ts, "LZWSM16-1").

device(#{
    fingerprint: [
        #{ model_id: "TS0011", manufacturer_name: "_TZ3000_hbxsdd6k" },
    ],
    model: "LZWSM16-1",
    vendor: "AVATTO",
    description: "1 gang switch module - (without neutral)",

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, on_off_countdown: true }),
        force_power_source("Mains (single phase)"),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
