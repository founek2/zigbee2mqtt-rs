// Tuya SP107E-Zigbee — LED music controller
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SP107E-Zigbee").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_zajeikkt" },
    ],
    model: "SP107E-Zigbee",
    vendor: "Tuya",
    description: "LED music controller",

    exposes: [
        e::light().with_color(["hs"]),
        e::composite("color_hs", "falling_dot_color", access::STATE_SET).with_label("Falling dot color").with_description("Falling dot color in music screen mode").with_feature(e::numeric("hue", access::STATE_SET).with_value_min(0).with_value_max(360)).with_feature(e::numeric("saturation", access::STATE_SET).with_value_min(0).with_value_max(100)),
        e::numeric("brightness_percent", access::STATE_SET).with_unit("%").with_description("Brightness").with_value_min(0).with_value_max(100).with_value_step(1),
        e::enum_("mode", access::STATE_SET, ["solid", "effects", "music_strip", "music_screen"]).with_description("Mode"),
        e::numeric("speed", access::STATE_SET).with_description("Effect speed (1 = fastest)").with_value_min(1).with_value_max(100).with_value_step(1),
        e::numeric("effect", access::STATE_SET).with_description("Effect (0 = auto cycle)").with_value_min(0).with_value_max(180).with_value_step(1),
        e::numeric("music_strip_pattern", access::STATE_SET).with_description("Music strip pattern (0 = auto cycle)").with_value_min(0).with_value_max(22).with_value_step(1),
        e::numeric("music_screen_pattern", access::STATE_SET).with_description("Music screen pattern (0 = auto cycle)").with_value_min(0).with_value_max(30).with_value_step(1),
        e::numeric("sensitivity", access::STATE_SET).with_unit("%").with_description("Microphone sensitivity").with_value_min(1).with_value_max(100).with_value_step(1),
        e::numeric("segment_count", access::STATE_SET).with_description("Number of segments").with_category("config").with_value_min(1).with_value_max(100).with_value_step(1),
        e::numeric("segment_pixels", access::STATE_SET).with_description("Pixels per segment").with_category("config").with_value_min(1).with_value_max(300).with_value_step(1),
        e::enum_("rgb_order", access::STATE_SET, ["RGB", "RBG", "GRB", "GBR", "BRG", "BGR"]).with_description("Colour channel order of the strip").with_category("config"),
        e::enum_("led_chip", access::STATE_SET, ["WS2811", "DMX512", "FW1935", "APA102", "SC6803", "WS2801", "UCS1903", "TM1812", "TM1814", "SK6812"]).with_description("LED driver chip used by the strip").with_category("config"),
    ],

    extend: [
        tuya::base(#{ query_on_configure: true }),
        tuya::datapoints([
            [1, "state", "onOff"],
            [5, "color", #{ from: |v, meta| #{ hue: parse_int(v.sub_string(0, 4), 16), saturation: parse_int(v.sub_string(4, 4), 16) / 10.0 }, to: |v, meta| {
                let hue = if v.hue != () { v.hue } else { v.h };
                let saturation = if v.saturation != () { v.saturation } else { v.s };
                let out = "";
                for n in [math_round(hue), math_round(saturation * 10.0), 1000.0] {
                    let hex = n.to_int().to_hex();
                    while hex.len() < 4 { hex = "0" + hex; }
                    out += hex;
                }
                out
            } }],
            [101, "segment_count", "raw"],
            [102, "segment_pixels", "raw"],
            [103, "rgb_order", #{ lookup: #{ "RGB": tuya::enum_(0), "RBG": tuya::enum_(1), "GRB": tuya::enum_(2), "GBR": tuya::enum_(3), "BRG": tuya::enum_(4), "BGR": tuya::enum_(5) }, fallback: "unknown" }],
            [104, "mode", #{ lookup: #{ "solid": tuya::enum_(1), "effects": tuya::enum_(2), "music_strip": tuya::enum_(3), "music_screen": tuya::enum_(4) } }],
            [106, "brightness_percent", "raw"],
            [107, "speed", "raw"],
            [108, "effect", "raw"],
            [109, "music_strip_pattern", "raw"],
            [110, "sensitivity", "raw"],
            [112, "led_chip", #{ lookup: #{ "WS2811": tuya::enum_(0), "DMX512": tuya::enum_(1), "FW1935": tuya::enum_(2), "APA102": tuya::enum_(3), "SC6803": tuya::enum_(4), "WS2801": tuya::enum_(5), "UCS1903": tuya::enum_(6), "TM1812": tuya::enum_(7), "TM1814": tuya::enum_(8), "SK6812": tuya::enum_(9) }, fallback: "unknown" }],
            [113, "falling_dot_color", #{ from: |v, meta| #{ hue: parse_int(v.sub_string(0, 4), 16), saturation: parse_int(v.sub_string(4, 4), 16) / 10.0 }, to: |v, meta| {
                let hue = if v.hue != () { v.hue } else { v.h };
                let saturation = if v.saturation != () { v.saturation } else { v.s };
                let out = "";
                for n in [math_round(hue), math_round(saturation * 10.0), 1000.0] {
                    let hex = n.to_int().to_hex();
                    while hex.len() < 4 { hex = "0" + hex; }
                    out += hex;
                }
                out
            } }],
            [114, "music_screen_pattern", "raw"],
        ]),
    ],
});
