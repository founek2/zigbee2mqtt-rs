// Tuya TS0001_switch_1_gang — 1-Gang switch with backlight
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0001_switch_1_gang").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_bmqxalil" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_w1tcofu8" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_ma3mhpx2" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_wijoqjk1" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_5rpu3r0d" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_bbebkwjk" },
    ],
    model: "TS0001_switch_1_gang",
    vendor: "Tuya",
    description: "1-Gang switch with backlight",
    white_label: [
        #{ vendor: "Homeetec", model: "Homeetec_37022454", description: "1 Gang switch with backlight", fingerprint: [#{ manufacturer_name: "_TZ3000_bmqxalil" }] },
        #{ vendor: "RoomsAI", model: "RoomsAI_37022454", description: "1 Gang switch with backlight", fingerprint: [#{ manufacturer_name: "_TZ3000_w1tcofu8" }] },
        #{ vendor: "Rely Electronics", model: "_TZ3000_5rpu3r0d", description: "1 gang, no neutral, switch with backlight", fingerprint: [#{ manufacturer_name: "_TZ3000_5rpu3r0d" }] },
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_on_behavior2: true, backlight_mode_off_on: #{ unless_manufacturer: ["_TZ3000_5rpu3r0d"] }, switch_type: #{ if_manufacturer: ["_TZ3000_5rpu3r0d"] }, on_off_countdown: #{ if_manufacturer: ["_TZ3000_5rpu3r0d"] }, indicator_mode: #{ if_manufacturer: ["_TZ3000_5rpu3r0d", "_TZ3000_bbebkwjk"] } }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
