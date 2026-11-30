// Moes ZP-LZ-FR2U — Zigbee 3.0 dual USB wireless socket plug
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZP-LZ-FR2U").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_cymsnfvf" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_2xlvlnez" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3210_2uk4z8ce" },
    ],
    model: "ZP-LZ-FR2U",
    vendor: "Moes",
    description: "Zigbee 3.0 dual USB wireless socket plug",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_outage_memory: true, indicator_mode: true, child_lock: true, endpoints: ["l1", "l2"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
    ],
});
