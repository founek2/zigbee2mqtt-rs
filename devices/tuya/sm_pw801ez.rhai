// Coswall SM-PW801EZ — 2 gang switch with USB
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SM-PW801EZ").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_rul9yxcc" },
    ],
    model: "SM-PW801EZ",
    vendor: "Coswall",
    description: "2 gang switch with USB",
    ota: true,
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power_on_behavior"],

    extend: [
        tuya::base(),
        tuya::on_off(#{ child_lock: true, endpoints: ["l1", "l2"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
