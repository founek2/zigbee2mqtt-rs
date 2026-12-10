// Mercator Ikuü SSWF01G — AC fan controller
// Port of the zigbee-herdsman-converters definition (src/devices/mercator.ts, "SSWF01G").

device(#{
    fingerprint: [
        #{ model_id: "TS0501", manufacturer_name: "_TZ3210_lzqq3u4r" },
        #{ model_id: "TS0501", manufacturer_name: "_TZ3210_4whigl8i" },
    ],
    model: "SSWF01G",
    vendor: "Mercator Ikuü",
    description: "AC fan controller",

    exposes: [
        e::switch_(),
        e::fan().with_state("fan_state").with_modes(["off", "low", "medium", "high", "on"]),
    ],

    from_zigbee: [fz::on_off(), fz::fan()],
    to_zigbee: [tz::fan_mode(), tz::on_off()],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genOta", #{ endpoint: 1 }),
        zcl::bind("genTime", #{ endpoint: 1 }),
        zcl::bind("genGroups", #{ endpoint: 1 }),
        zcl::bind("genScenes", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("manuSpecificTuya", #{ endpoint: 1 }),
        zcl::bind("hvacFanCtrl", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("hvacFanCtrl", "fanMode", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::write("hvacFanCtrl", "fanModeSequence", "enum8", 0, #{ endpoint: 1 }),
    ],
});
