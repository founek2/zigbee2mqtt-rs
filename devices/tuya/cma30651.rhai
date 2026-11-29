// ClickSmart+ CMA30651 — 13A Smart Switched Fused Connection Unit
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "CMA30651").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3210_fhx7lk3d" },
    ],
    model: "CMA30651",
    vendor: "ClickSmart+",
    description: "13A Smart Switched Fused Connection Unit",

    extend: [
        tuya::base(),
        tuya::on_off(#{ on_off_countdown: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
