// Gledopto GL-SPI-206P — SPI pixel controller RGBCCT/RGBW/RGB
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-SPI-206P").
// A Tuya light: state, brightness, color temperature and color go in one request (bursts of
// requests can hang its MCU, Koenkk/zigbee2mqtt#32754); brightness is 10-1000 and color
// temperature 0-1000 (0 = warm) on the device. Scenes and music modes are raw datapoints.

const SCENES = #{
    ice_land_blue: [0x01, 0x15, 0x0a, 0x52, 0x52, 0xe0, 0x00, 0x00, 0x64, 0x00, 0xc1, 0x61, 0x00, 0xb4, 0x30, 0x00, 0xb5, 0x52, 0x00, 0xc4, 0x63],
    glacier_express: [0x01, 0x16, 0x0a, 0x64, 0x64, 0x60, 0x00, 0x00, 0x64, 0x00, 0x92, 0x5f, 0x00, 0xc6, 0x60],
    sea_of_clouds: [0x01, 0x17, 0x03, 0x5e, 0x5e, 0x60, 0x00, 0x00, 0x64, 0x00, 0x38, 0x2f, 0x00, 0x1e, 0x5c, 0x00, 0xd5, 0x45, 0x01, 0x1a, 0x64],
    fireworks_at_sea: [0x01, 0x18, 0x02, 0x64, 0x64, 0xe0, 0x00, 0x00, 0x64, 0x00, 0xb2, 0x39, 0x01, 0x0a, 0x64, 0x01, 0x2d, 0x64, 0x01, 0x3f, 0x64],
    firefly_night: [0x01, 0x1a, 0x03, 0x4b, 0x4b, 0xe0, 0x00, 0x00, 0x64, 0x00, 0xe0, 0x39, 0x01, 0x09, 0x53],
    grass_land: [0x01, 0x1c, 0x0a, 0x5a, 0x5a, 0xe0, 0x00, 0x00, 0x52, 0x00, 0x9d, 0x64, 0x00, 0x8e, 0x64],
    northern_lights: [0x01, 0x1d, 0x03, 0x52, 0x52, 0xe0, 0x00, 0x00, 0x64, 0x00, 0xae, 0x64, 0x00, 0xa6, 0x64, 0x00, 0xc1, 0x64, 0x00, 0xcc, 0x64],
    late_autumn: [0x01, 0x1e, 0x0a, 0x52, 0x52, 0xe0, 0x00, 0x00, 0x64, 0x00, 0x19, 0x64, 0x00, 0x22, 0x5e, 0x00, 0x2c, 0x5b, 0x00, 0x14, 0x64, 0x00, 0x0c, 0x64],
    game: [0x01, 0x1f, 0x02, 0x5f, 0x5f, 0x60, 0x00, 0x00, 0x64, 0x01, 0x10, 0x64, 0x00, 0xd2, 0x64, 0x00, 0xad, 0x64, 0x00, 0x8b, 0x64],
    holiday: [0x01, 0x20, 0x0a, 0x55, 0x55, 0x60, 0x00, 0x00, 0x64, 0x00, 0xc2, 0x58, 0x01, 0x3e, 0x33, 0x00, 0xff, 0x46, 0x01, 0x1d, 0x64],
    party: [0x01, 0x22, 0x04, 0x64, 0x64, 0x60, 0x00, 0x00, 0x64, 0x00, 0xd7, 0x5c, 0x00, 0xbc, 0x53, 0x00, 0x37, 0x1e, 0x00, 0x2c, 0x3f, 0x01, 0x61, 0x3f],
    trend: [0x01, 0x23, 0x02, 0x64, 0x64, 0x60, 0x00, 0x00, 0x64, 0x01, 0x08, 0x4b, 0x00, 0xb1, 0x2f, 0x00, 0xcd, 0x57],
    meditation: [0x01, 0x25, 0x03, 0x43, 0x43, 0x60, 0x00, 0x00, 0x64, 0x00, 0xb7, 0x35, 0x00, 0x9b, 0x54, 0x00, 0xcd, 0x61],
    dating: [0x01, 0x26, 0x01, 0x59, 0x59, 0xe0, 0x00, 0x00, 0x64, 0x01, 0x19, 0x47, 0x01, 0x49, 0x3d, 0x00, 0xcd, 0x61, 0x00, 0x26, 0x64],
    valentines_day: [0x01, 0x2a, 0x01, 0x64, 0x64, 0x60, 0x00, 0x00, 0x64, 0x01, 0x15, 0x64, 0x01, 0x05, 0x64, 0x01, 0x45, 0x64, 0x01, 0x2f, 0x64],
    neon_world: [0x01, 0x37, 0x0a, 0x5a, 0x5a, 0x60, 0x00, 0x00, 0x64, 0x00, 0x33, 0x58, 0x00, 0x18, 0x64, 0x01, 0x00, 0x45, 0x00, 0xe3, 0x5e, 0x00, 0xac, 0x30],
};
// herdsman's order of SCENE_DATA, for the first match of an incoming scene
const SCENE_ORDER = ["ice_land_blue", "glacier_express", "sea_of_clouds", "fireworks_at_sea", "firefly_night", "grass_land", "northern_lights", "late_autumn", "game", "holiday", "party", "trend", "meditation", "dating", "valentines_day", "neon_world"];

// the music modes differ in byte 2 and 3; byte 5 is the sensitivity
fn music_data(mode) {
    let head = switch mode {
        "rock" => [0x00, 0x03], "jazz" => [0x00, 0x02], "classic" => [0x00, 0x12],
        "rolling" => [0x01, 0x12], "energy" => [0x02, 0x12], "spectrum" => [0x03, 0x12], _ => (),
    };
    if head == () { return (); }
    let level = if mode == "jazz" { 0x50 } else { 0x64 };
    [0x01, 0x01] + head + [0x64, 0x32, 0x01, 0x00, 0x00, 0x64, 0x00, 0x00, level, 0x00, 0x78, level, 0x00, 0xf0, level,
        0x00, 0x3c, level, 0x00, 0xb4, level, 0x01, 0x2c, level, 0x00, 0x00, 0x00]
}
const MUSIC_ORDER = ["rock", "jazz", "classic", "rolling", "energy", "spectrum"];

// tuya.valueConverterBasic.scale(1, 254, 10, 1000) and (370, 153, 0, 1000)
fn brightness_to(v) { map_number_range(v, 1, 254, 10, 1000) }
fn brightness_from(v) { map_number_range(v, 10, 1000, 1, 254) }
fn color_temp_to(v) { map_number_range(v, 370, 153, 0, 1000) }

fn same_bytes(a, b) {
    if a.len() != b.len() { return false; }
    for i in 0..a.len() { if a[i] != b[i] { return false; } }
    true
}

fn number_within_range(n, min, max) { if n > max { max } else if n < min { min } else { n } }

// one request with the on/off datapoint and, when on with a brightness, color or color
// temperature, the work mode (when it changes) and the white or colour values
fn light_set(meta) {
    let message = meta.message;
    let state = meta.state ?? #{};
    let command = js_string(message.state ?? "ON").to_upper();
    validate_value(command, ["ON", "OFF", "TOGGLE"]);
    let on = if command == "TOGGLE" { state.state != "ON" } else { command == "ON" };
    let dps = [[1, tuya::DP_BOOL, on]];
    if !on || !("brightness" in message || "color" in message || "color_temp" in message) {
        return #{ actions: [tuya::send_dps(dps)], state: #{ state: if on { "ON" } else { "OFF" } } };
    }
    let white = "color_temp" in message || (!("color" in message) && state.work_mode == "white");
    let work_mode = if white { "white" } else { "colour" };
    if state.work_mode != work_mode { dps.push([2, tuya::DP_ENUM, if white { 0 } else { 1 }]); }
    let brightness = number_within_range(to_number(message.brightness ?? state.brightness ?? 254, "brightness"), 1, 254);
    let device_brightness = brightness_to(brightness);
    if white {
        let color_temp = number_within_range(to_number(message.color_temp ?? state.color_temp ?? 370, "color_temp"), 153, 370);
        dps += [[4, tuya::DP_VALUE, color_temp_to(color_temp)], [3, tuya::DP_VALUE, device_brightness]];
        return #{ actions: [tuya::send_dps(dps)],
                  state: #{ state: "ON", work_mode: work_mode, color_mode: "color_temp", brightness: brightness, color_temp: color_temp } };
    }
    // state.color may still be in the format of the previous definition ({h, s}, {x, y}, {hex})
    let hsv = color_hsv(message.color ?? state.color ?? #{ hue: 0, saturation: 100 });
    let color = #{ hue: math_round(hsv.hue ?? 0) % 360, saturation: number_within_range(math_round(hsv.saturation ?? 100), 0, 100) };
    let payload = buffer::from([0x00, 0x01, 0x01, 0x14, 0x00, 0, 0, 0, 0, 0, 0]);
    payload.write_uint16_be(color.hue, 5);
    payload.write_uint16_be(color.saturation * 10, 7);
    payload.write_uint16_be(device_brightness, 9);
    dps.push([61, tuya::DP_RAW, payload]);
    #{ actions: [tuya::send_dps(dps)],
       state: #{ state: "ON", work_mode: work_mode, color_mode: "hs", brightness: brightness, color: color } }
}

// the music mode and its sensitivity, switching the light on and to music first
fn music_set(key, value, meta) {
    let state = meta.state ?? #{};
    let actions = [];
    if state.state != "ON" { actions.push(tuya::send_dp(1, tuya::DP_BOOL, true)); }
    if state.work_mode != "music" { actions.push(tuya::send_dp(2, tuya::DP_ENUM, 3)); }
    let mode = if js_truthy(state.music_mode) { state.music_mode } else { "rock" };
    let current = js_number(state.music_sensitivity);
    let sensitivity = if js_truthy(current) { current } else { 50 };
    if key == "music_mode" { mode = value; } else if key == "music_sensitivity" { sensitivity = js_number(value); }
    let data = music_data(mode);
    if data == () { throw `Unknown music mode: ${mode}`; }
    data[5] = math_max([1, math_min([100, sensitivity])]);
    actions.push(tuya::send_dp(52, tuya::DP_RAW, buffer::from(data)));
    #{ actions: actions, state: #{ state: "ON", work_mode: "music", music_mode: mode, music_sensitivity: sensitivity } }
}

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_8fffc3kb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_gt5al3bl" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_gt5al3bl" },
    ],
    model: "GL-SPI-206P",
    vendor: "Gledopto",
    description: "SPI pixel controller RGBCCT/RGBW/RGB",

    exposes: [
        e::light().with_brightness().with_color_temp([153, 370]).with_color(["hs"]).set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET).set_access("color_temp", access::STATE_SET).set_access("color_hs", access::STATE_SET),
        e::enum_("scene", access::STATE_SET, ["ice_land_blue", "glacier_express", "sea_of_clouds", "fireworks_at_sea", "firefly_night", "grass_land", "northern_lights", "late_autumn", "game", "holiday", "party", "trend", "meditation", "dating", "valentines_day", "neon_world"]).with_description("Scenes selection"),
        e::enum_("music_mode", access::STATE_SET, ["rock", "jazz", "classic", "rolling", "energy", "spectrum"]).with_description("Local music"),
        e::numeric("music_sensitivity", access::STATE_SET).with_description("Music rhythm sensitivity (1-100)").with_value_min(1).with_value_max(100),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::binary("do_not_disturb", access::STATE_SET, "ON", "OFF"),
        e::enum_("light_bead_sequence", access::STATE_SET, ["RGB", "RBG", "GRB", "GBR", "BRG", "BGR", "RGBW", "RBGW", "GRBW", "GBRW", "BRGW", "BGRW", "WRGB", "WRBG", "WGRB", "WGBR", "WBRG", "WBGR"]),
        e::enum_("chip_type", access::STATE_SET, ["WS2801", "LPD6803", "LPD8803", "WS2811", "TM1814B", "TM1934A", "SK6812", "SK9822", "UCS8904B", "WS2805"]),
        e::numeric("lightpixel_number_set", access::STATE_SET).with_value_min(10).with_value_max(1000),
        e::enum_("work_mode", access::STATE_SET, ["white", "colour", "scene", "music"]),
    ],
    to_zigbee: [
        #{ key: ["state", "brightness", "color", "color_temp", "transition"],
           convert_set: |key, value, meta| light_set(meta),
           convert_get: |key, meta| tz::light_color_colortemp().convert_get(key, meta) },
        #{ key: ["music_mode", "music_sensitivity"], convert_set: |key, value, meta| music_set(key, value, meta) },
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            // incoming DP2 uses this first entry (also the color mode), the next one sets work_mode
            [2, (), #{ from: |v, meta| {
                let out = #{};
                let modes = ["white", "colour", "scene", "music"];
                if v >= 0 && v < modes.len() { out.work_mode = modes[v]; }
                if v == 0 { out.color_mode = "color_temp"; } else if v == 1 { out.color_mode = "hs"; }
                out
            } }],
            [2, "work_mode", #{ lookup: [["white", tuya::enum_(0)], ["colour", tuya::enum_(1)], ["scene", tuya::enum_(2)], ["music", tuya::enum_(3)]] }],
            // only in white mode: in colour mode the brightness is part of DP61
            [3, (), #{ from: |v, meta| if (meta.state ?? #{}).work_mode == "white" { #{ brightness: brightness_from(v) } } else { #{} } }],
            [4, "color_temp", #{ scale: [370, 153, 0, 1000] }],
            // 0x00, mode (0x01 = colour), gradient, 0x14, segment, hue (0-360), saturation (0-1000), value (10-1000)
            [61, (), #{ from: |v, meta| {
                let data = buffer::from(v);
                if data.len() < 11 || data[1] == 0x00 { return #{}; }
                #{ color_mode: "hs",
                   color: #{ hue: data.read_uint16_be(5), saturation: math_round(data.read_uint16_be(7) / 10.0) },
                   brightness: brightness_from(data.read_uint16_be(9)) }
            } }],
            [7, "countdown", "countdown"],
            // incoming DP51: the scene of the same bytes, else null; the next entry sets the scene
            [51, (), #{ from: |v, meta| {
                let name = ();
                for s in global::SCENE_ORDER { if name == () && same_bytes(v, global::SCENES[s]) { name = s; } }
                #{ scene: name }
            } }],
            [51, "scene", #{ to: |v, meta| {
                let data = global::SCENES[js_string(v)];
                if data == () { throw `Unknown scene: ${js_string(v)}`; }
                data
            } }],
            // incoming DP52: the music mode of the same first four bytes, else null
            [52, (), #{ from: |v, meta| {
                let name = ();
                for mode in global::MUSIC_ORDER {
                    let d = music_data(mode);
                    if name == () && v.len() >= 4 && v[0] == d[0] && v[1] == d[1] && v[2] == d[2] && v[3] == d[3] { name = mode; }
                }
                #{ music_mode: name }
            } }],
            [52, "music_mode", #{ to: |v, meta| {
                let data = music_data(js_string(v));
                if data == () { throw `Unknown music mode: ${js_string(v)}`; }
                data
            } }],
            [53, "lightpixel_number_set", "raw"],
            [101, "light_bead_sequence", #{ lookup: [["RGB", tuya::enum_(0)], ["RBG", tuya::enum_(1)], ["GRB", tuya::enum_(2)], ["GBR", tuya::enum_(3)], ["BRG", tuya::enum_(4)], ["BGR", tuya::enum_(5)], ["RGBW", tuya::enum_(6)], ["RBGW", tuya::enum_(7)], ["GRBW", tuya::enum_(8)], ["GBRW", tuya::enum_(9)], ["BRGW", tuya::enum_(10)], ["BGRW", tuya::enum_(11)], ["WRGB", tuya::enum_(12)], ["WRBG", tuya::enum_(13)], ["WGRB", tuya::enum_(14)], ["WGBR", tuya::enum_(15)], ["WBRG", tuya::enum_(16)], ["WBGR", tuya::enum_(17)]] }],
            [102, "chip_type", #{ lookup: [["WS2801", tuya::enum_(0)], ["LPD6803", tuya::enum_(1)], ["LPD8803", tuya::enum_(2)], ["WS2811", tuya::enum_(3)], ["TM1814B", tuya::enum_(4)], ["TM1934A", tuya::enum_(5)], ["SK6812", tuya::enum_(6)], ["SK9822", tuya::enum_(7)], ["UCS8904B", tuya::enum_(8)], ["WS2805", tuya::enum_(9)]] }],
            [103, "do_not_disturb", "onOff"],
        ]),
    ],
});
