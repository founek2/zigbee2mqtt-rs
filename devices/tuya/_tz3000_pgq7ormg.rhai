// iHseno _TZ3000_pgq7ormg — 1 gang switch module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "_TZ3000_pgq7ormg").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_pgq7ormg" },
    ],
    model: "_TZ3000_pgq7ormg",
    vendor: "iHseno",
    description: "1 gang switch module",

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, on_off_countdown: true, indicator_mode: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
