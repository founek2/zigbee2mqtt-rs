// Mercator Ikuü SSW03G — Triple switch
// Port of the zigbee-herdsman-converters definition (src/devices/mercator.ts, "SSW03G").

device(#{
    fingerprint: [
        #{ model_id: "TS0013", manufacturer_name: "_TZ3000_khtlvdfc" },
    ],
    model: "SSW03G",
    vendor: "Mercator Ikuü",
    description: "Triple switch",
    endpoints: #{ left: 1, center: 2, right: 3 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ backlight_mode_low_medium_high: true, endpoints: ["left", "center", "right"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
