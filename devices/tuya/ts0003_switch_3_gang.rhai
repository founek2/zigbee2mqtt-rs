// Tuya TS0003_switch_3_gang — 3-Gang switch with backlight
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0003_switch_3_gang").

device(#{
    fingerprint: [
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_pv4puuxi" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_avky2mvc" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_785olaiq" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_qxcnwv26" },
    ],
    model: "TS0003_switch_3_gang",
    vendor: "Tuya",
    description: "3-Gang switch with backlight",
    white_label: [
        #{ vendor: "Homeetec", model: "37022474_1", description: "3 Gang switch with backlight", fingerprint: [#{ manufacturer_name: "_TZ3000_pv4puuxi" }] },
        #{ vendor: "RoomsAI", model: "37022474_2", description: "3 Gang switch with backlight", fingerprint: [#{ manufacturer_name: "_TZ3000_avky2mvc" }] },
        #{ vendor: "Nova Digital", model: "WS-US-ZB", description: "3 Gang switch with backlight", fingerprint: [#{ manufacturer_name: "_TZ3000_785olaiq" }] },
        #{ vendor: "Nova Digital", model: "FZB-3", description: "3 Gang physical switch with backlight", fingerprint: [#{ manufacturer_name: "_TZ3000_qxcnwv26" }] },
    ],
    endpoints: #{ left: 1, center: 2, right: 3 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_on_behavior2: true, backlight_mode_off_on: true, endpoints: ["left", "center", "right"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
    ],
});
