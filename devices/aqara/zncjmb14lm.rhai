// Aqara ZNCJMB14LM — Smart touch panel S1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.n4acn4").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.n4acn4"],
    model: "ZNCJMB14LM",
    vendor: "Aqara",
    description: "Smart touch panel S1",
    ota: true,
    endpoints: #{ left: 1, center: 2, right: 3 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("left"),
        e::switch_().with_endpoint("center"),
        e::switch_().with_endpoint("right"),
        e::binary("standby_enabled", access::STATE_SET, true, false).with_description("Enable standby"),
        e::enum_("theme", access::STATE_SET, ["classic", "concise"]).with_description("Display theme"),
        e::enum_("beep_volume", access::STATE_SET, ["mute", "low", "medium", "high"]).with_description("Beep volume"),
        e::numeric("lcd_brightness", access::STATE_SET).with_unit("%").with_description("LCD brightness (will not persist if auto-brightness is enabled)").with_value_min(1).with_value_max(100),
        e::enum_("language", access::STATE_SET, ["chinese", "english"]).with_description("Interface language"),
        e::enum_("screen_saver_style", access::STATE_SET, ["classic", "analog clock"]).with_description("Screen saver style"),
        e::numeric("standby_time", access::STATE_SET).with_unit("s").with_description("Display standby time").with_value_min(0).with_value_max(65534),
        e::enum_("font_size", access::STATE_SET, ["small", "medium", "large"]).with_description("Display font size"),
        e::binary("lcd_auto_brightness_enabled", access::STATE_SET, true, false).with_description("Enable LCD auto brightness"),
        e::enum_("homepage", access::STATE_SET, ["scene", "feel", "thermostat", "switch"]).with_description("Default display homepage"),
        e::binary("screen_saver_enabled", access::STATE_SET, true, false).with_description("Enable screen saver"),
        e::numeric("standby_lcd_brightness", access::STATE_SET).with_unit("%").with_description("Standby LCD brightness").with_value_min(1).with_value_max(100),
        e::enum_("available_switches", access::STATE_SET, ["none", "1", "2", "3", "1 and 2", "1 and 3", "2 and 3", "all"]).with_description("Control which switches are available in the switches screen (none disables switches screen)"),
        e::composite("switch_1_text_icon", "switch_1_text_icon", access::STATE_SET).with_description("Switch 1 text and icon").with_feature(e::enum_("switch_1_icon", access::STATE_SET, ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]).with_description("Icon")).with_feature(e::text("switch_1_text", access::STATE_SET).with_description("Text")),
        e::composite("switch_2_text_icon", "switch_2_text_icon", access::STATE_SET).with_description("Switch 2 text and icon").with_feature(e::enum_("switch_2_icon", access::STATE_SET, ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]).with_description("Icon")).with_feature(e::text("switch_2_text", access::STATE_SET).with_description("Text")),
        e::composite("switch_3_text_icon", "switch_3_text_icon", access::STATE_SET).with_description("Switch 3 text and icon").with_feature(e::enum_("switch_3_icon", access::STATE_SET, ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]).with_description("Icon")).with_feature(e::text("switch_3_text", access::STATE_SET).with_description("Text")),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_smart_panel()],
    to_zigbee: [tz::on_off(), lumi::tz_smart_panel()],

    extend: [lumi::zigbee_ota()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
