// ClickSmart+ CSP041 — 1 gang switch module without neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "CSP041").

device(#{
    fingerprint: [
        #{ model_id: "TS0011", manufacturer_name: "_TZ3000_uaa34g7v" },
    ],
    model: "CSP041",
    vendor: "ClickSmart+",
    description: "1 gang switch module without neutral wire",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
