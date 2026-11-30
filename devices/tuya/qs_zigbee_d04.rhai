// LEDRON QS-Zigbee-D04 — 0-10v dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "QS-Zigbee-D04").

device(#{
    fingerprint: [
        #{ model_id: "TS110E", manufacturer_name: "_TZ3210_guijtl8k" },
        #{ model_id: "TS110E", manufacturer_name: "_TZ3210_hquixjeg" },
    ],
    model: "QS-Zigbee-D04",
    vendor: "LEDRON",
    description: "0-10v dimmer",
    white_label: [
        #{ vendor: "Ledron", model: "QS-Zigbee-D06-DC", description: "Dimmer 12-36v", fingerprint: [#{ manufacturer_name: "_TZ3210_hquixjeg" }] },
    ],

    exposes: [
        e::light().with_brightness().with_min_brightness().with_max_brightness(),
    ],

    from_zigbee: [tuya::fz_ts110e(), fz::on_off()],
    to_zigbee: [tuya::tz_ts110e_onoff_brightness(), tuya::tz_ts110e_options(), tz::light_brightness_move()],

    extend: [
        tuya::base(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
