// Tuya TS0222 — Light intensity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0222").

device(#{
    fingerprint: [
        #{ model_id: "TS0222", manufacturer_name: "_TYZB01_4mdqxxnn" },
        #{ model_id: "TS0222", manufacturer_name: "_TYZB01_m6ec2pgj" },
        #{ model_id: "TS0222", manufacturer_name: "_TZ3000_do6txrcw" },
        #{ model_id: "TS0222", manufacturer_name: "_TZ3000_7kscdesh" },
        #{ model_id: "TS0222", manufacturer_name: "_TZ3000_hy6ncvmw" },
        #{ model_id: "TS0222", manufacturer_name: "_TZ3000_7y90pany" },
    ],
    model: "TS0222",
    vendor: "Tuya",
    description: "Light intensity sensor",

    exposes: [
        e::battery(),
    ],

    from_zigbee: [fz::battery(), tuya::fz_ts0222()],

    extend: [
        illuminance(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
