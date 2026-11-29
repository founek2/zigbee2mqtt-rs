// Tuya ZN231392 — Smart water/gas valve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZN231392").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_rk2yzt0u" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_o4cjetlm" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_o4cjetlm" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_iedbgyxt" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_h3noz0a5" },
        #{ model_id: "TS0001", manufacturer_name: "_TYZB01_4tlksk8a" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_5ucujjts" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_h8ngtlxy" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_w0ypwa1f" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_wpueorev" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_cmcjbqup" },
        #{ model_id: "TS0011", manufacturer_name: "_TYZB01_rifa0wlb" },
    ],
    model: "ZN231392",
    vendor: "Tuya",
    description: "Smart water/gas valve",

    extend: [
        tuya::base(),
        tuya::on_off(#{ indicator_mode: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::read("genOnOff", ["onOff", "moesStartUpOnOff"], #{ endpoint: 1 }),
    ],
});
