// Tuya TS0601_6gang_switch_2 — 6 gang touch panel switch with power monitoring and configurable indicator colors
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_6gang_switch_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_hbxadcl0" },
    ],
    model: "TS0601_6gang_switch_2",
    vendor: "Tuya",
    description: "6 gang touch panel switch with power monitoring and configurable indicator colors",
    endpoints: #{ button_1: 1, button_2: 1, button_3: 1, button_4: 1, button_5: 1, button_6: 1, all: 1 },
    multi_endpoint: true,
    multi_endpoint_skip: ["indicator_color_mode"],

    exposes: [
        tuya::exposes::switch_().with_endpoint("button_1"),
        tuya::exposes::switch_().with_endpoint("button_2"),
        tuya::exposes::switch_().with_endpoint("button_3"),
        tuya::exposes::switch_().with_endpoint("button_4"),
        tuya::exposes::switch_().with_endpoint("button_5"),
        tuya::exposes::switch_().with_endpoint("button_6"),
        tuya::exposes::switch_().with_endpoint("all"),
        e::energy(),
        e::power(),
        e::current(),
        e::voltage(),
        e::child_lock(),
        e::binary("backlight", access::STATE_SET, "ON", "OFF").with_description("Indicator backlight"),
        e::binary("indicator", access::STATE_SET, "ON", "OFF").with_description("LED indicator"),
        e::enum_("indicator_color_mode", access::STATE_SET, ["single", "multi"]).with_description("Use separate ON and OFF colours per button (multi)").with_category("config"),
        tuya::exposes::power_on_behavior(),
        e::enum_("power_on_behavior_1", access::STATE_SET, ["off", "on", "previous"]).with_description("Button 1 power-on behavior"),
        e::enum_("power_on_behavior_2", access::STATE_SET, ["off", "on", "previous"]).with_description("Button 2 power-on behavior"),
        e::enum_("power_on_behavior_3", access::STATE_SET, ["off", "on", "previous"]).with_description("Button 3 power-on behavior"),
        e::enum_("power_on_behavior_4", access::STATE_SET, ["off", "on", "previous"]).with_description("Button 4 power-on behavior"),
        e::enum_("power_on_behavior_5", access::STATE_SET, ["off", "on", "previous"]).with_description("Button 5 power-on behavior"),
        e::enum_("power_on_behavior_6", access::STATE_SET, ["off", "on", "previous"]).with_description("Button 6 power-on behavior"),
        indicator_color_expose("button_1", "color", "On color"),
        indicator_color_expose("button_1", "color_off", "Off color"),
        e::numeric("brightness_on", access::STATE_SET).with_label("On brightness").with_unit("%").with_category("config").with_value_min(0).with_value_max(100).with_endpoint("button_1"),
        e::numeric("brightness_off", access::STATE_SET).with_label("Off brightness").with_unit("%").with_category("config").with_value_min(0).with_value_max(100).with_endpoint("button_1"),
        indicator_color_expose("button_2", "color", "On color"),
        indicator_color_expose("button_2", "color_off", "Off color"),
        e::numeric("brightness_on", access::STATE_SET).with_label("On brightness").with_unit("%").with_category("config").with_value_min(0).with_value_max(100).with_endpoint("button_2"),
        e::numeric("brightness_off", access::STATE_SET).with_label("Off brightness").with_unit("%").with_category("config").with_value_min(0).with_value_max(100).with_endpoint("button_2"),
        indicator_color_expose("button_3", "color", "On color"),
        indicator_color_expose("button_3", "color_off", "Off color"),
        e::numeric("brightness_on", access::STATE_SET).with_label("On brightness").with_unit("%").with_category("config").with_value_min(0).with_value_max(100).with_endpoint("button_3"),
        e::numeric("brightness_off", access::STATE_SET).with_label("Off brightness").with_unit("%").with_category("config").with_value_min(0).with_value_max(100).with_endpoint("button_3"),
        indicator_color_expose("button_4", "color", "On color"),
        indicator_color_expose("button_4", "color_off", "Off color"),
        e::numeric("brightness_on", access::STATE_SET).with_label("On brightness").with_unit("%").with_category("config").with_value_min(0).with_value_max(100).with_endpoint("button_4"),
        e::numeric("brightness_off", access::STATE_SET).with_label("Off brightness").with_unit("%").with_category("config").with_value_min(0).with_value_max(100).with_endpoint("button_4"),
        indicator_color_expose("button_5", "color", "On color"),
        indicator_color_expose("button_5", "color_off", "Off color"),
        e::numeric("brightness_on", access::STATE_SET).with_label("On brightness").with_unit("%").with_category("config").with_value_min(0).with_value_max(100).with_endpoint("button_5"),
        e::numeric("brightness_off", access::STATE_SET).with_label("Off brightness").with_unit("%").with_category("config").with_value_min(0).with_value_max(100).with_endpoint("button_5"),
        indicator_color_expose("button_6", "color", "On color"),
        indicator_color_expose("button_6", "color_off", "Off color"),
        e::numeric("brightness_on", access::STATE_SET).with_label("On brightness").with_unit("%").with_category("config").with_value_min(0).with_value_max(100).with_endpoint("button_6"),
        e::numeric("brightness_off", access::STATE_SET).with_label("Off brightness").with_unit("%").with_category("config").with_value_min(0).with_value_max(100).with_endpoint("button_6"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_button_1", "onOff"],
            [2, "state_button_2", "onOff"],
            [3, "state_button_3", "onOff"],
            [4, "state_button_4", "onOff"],
            [5, "state_button_5", "onOff"],
            [6, "state_button_6", "onOff"],
            [15, "power_on_behavior", "powerOnBehavior"],
            [16, "backlight", "onOff"],
            [20, "energy", "divideBy100"],
            [21, "current", "divideBy1000"],
            [22, "power", "divideBy10"],
            [23, "voltage", "divideBy10"],
            [29, "power_on_behavior_1", "powerOnBehaviorEnum"],
            [30, "power_on_behavior_2", "powerOnBehaviorEnum"],
            [31, "power_on_behavior_3", "powerOnBehaviorEnum"],
            [32, "power_on_behavior_4", "powerOnBehaviorEnum"],
            [33, "power_on_behavior_5", "powerOnBehaviorEnum"],
            [34, "power_on_behavior_6", "powerOnBehaviorEnum"],
            [101, "child_lock", "lockUnlock"],
            [107, (), #{ from: |v, meta| indicators_from(v) }],
            [107, "indicator_color_mode", #{ to: |v, meta| indicators_to("indicator_color_mode", v, meta) }],
            [107, "color_button_1", #{ to: |v, meta| indicators_to("color", v, meta) }],
            [107, "color_off_button_1", #{ to: |v, meta| indicators_to("color_off", v, meta) }],
            [107, "brightness_on_button_1", #{ to: |v, meta| indicators_to("brightness_on", v, meta) }],
            [107, "brightness_off_button_1", #{ to: |v, meta| indicators_to("brightness_off", v, meta) }],
            [107, "color_button_2", #{ to: |v, meta| indicators_to("color", v, meta) }],
            [107, "color_off_button_2", #{ to: |v, meta| indicators_to("color_off", v, meta) }],
            [107, "brightness_on_button_2", #{ to: |v, meta| indicators_to("brightness_on", v, meta) }],
            [107, "brightness_off_button_2", #{ to: |v, meta| indicators_to("brightness_off", v, meta) }],
            [107, "color_button_3", #{ to: |v, meta| indicators_to("color", v, meta) }],
            [107, "color_off_button_3", #{ to: |v, meta| indicators_to("color_off", v, meta) }],
            [107, "brightness_on_button_3", #{ to: |v, meta| indicators_to("brightness_on", v, meta) }],
            [107, "brightness_off_button_3", #{ to: |v, meta| indicators_to("brightness_off", v, meta) }],
            [107, "color_button_4", #{ to: |v, meta| indicators_to("color", v, meta) }],
            [107, "color_off_button_4", #{ to: |v, meta| indicators_to("color_off", v, meta) }],
            [107, "brightness_on_button_4", #{ to: |v, meta| indicators_to("brightness_on", v, meta) }],
            [107, "brightness_off_button_4", #{ to: |v, meta| indicators_to("brightness_off", v, meta) }],
            [107, "color_button_5", #{ to: |v, meta| indicators_to("color", v, meta) }],
            [107, "color_off_button_5", #{ to: |v, meta| indicators_to("color_off", v, meta) }],
            [107, "brightness_on_button_5", #{ to: |v, meta| indicators_to("brightness_on", v, meta) }],
            [107, "brightness_off_button_5", #{ to: |v, meta| indicators_to("brightness_off", v, meta) }],
            [107, "color_button_6", #{ to: |v, meta| indicators_to("color", v, meta) }],
            [107, "color_off_button_6", #{ to: |v, meta| indicators_to("color_off", v, meta) }],
            [107, "brightness_on_button_6", #{ to: |v, meta| indicators_to("brightness_on", v, meta) }],
            [107, "brightness_off_button_6", #{ to: |v, meta| indicators_to("brightness_off", v, meta) }],
            [109, "indicator", "onOff"],
            [136, "state_all", "onOff"],
        ]),
    ],
});

// sixGangIndicatorColorExpose
fn indicator_color_expose(endpoint, property, label) {
    e::composite("color_hs", property, access::STATE_SET)
        .with_label(label)
        .with_feature(e::numeric("hue", access::STATE_SET).with_value_min(0).with_value_max(360))
        .with_feature(e::numeric("saturation", access::STATE_SET).with_value_min(0).with_value_max(100))
        .with_endpoint(endpoint)
        .with_category("config")
}

// Datapoint 107 holds the indicators of all buttons: the color mode, then for each button the
// brightness, hue and saturation while it is on, and the same while it is off
fn indicators_from(v) {
    if v.len() != 61 { return #{}; }
    let result = #{ indicator_color_mode: if v[0] == 1 { "multi" } else { "single" } };
    for n in 1..=6 {
        let offset = n * 10 - 9;
        result[`brightness_on_button_${n}`] = v[offset];
        result[`brightness_off_button_${n}`] = v[offset + 5];
        result[`color_button_${n}`] = indicator_color(v, offset + 1);
        result[`color_off_button_${n}`] = indicator_color(v, offset + 6);
    }
    result
}

fn indicator_color(v, offset) {
    #{ hue: v.read_uint16_be(offset), saturation: v.read_uint16_be(offset + 2) / 10.0 }
}

// sixGangIndicatorPayload: the state with one setting changed
fn indicators_to(key, value, meta) {
    let settings = meta.state;
    if key == "indicator_color_mode" {
        settings[key] = value;
    } else {
        let buttons = ["button_1", "button_2", "button_3", "button_4", "button_5", "button_6"];
        if meta.endpoint_name !in buttons { throw `Unknown indicator endpoint '${js_string(meta.endpoint_name)}'`; }
        if key.starts_with("brightness") { assert_number(value, key); }
        settings[`${key}_${meta.endpoint_name}`] = value;
    }
    let data = buffer::alloc(61);
    data[0] = if settings.indicator_color_mode == "multi" { 1 } else { 0 };
    for n in 1..=6 {
        let offset = n * 10 - 9;
        let on = settings[`color_button_${n}`];
        let off = settings[`color_off_button_${n}`];
        // Without an OFF color, the OFF half mirrors the ON color
        if off == () { off = on; }
        data = write_indicator(data, offset, settings[`brightness_on_button_${n}`], "brightness_on", 100, on);
        data = write_indicator(data, offset + 5, settings[`brightness_off_button_${n}`], "brightness_off", 10, off);
    }
    data
}

fn write_indicator(data, offset, brightness, name, default_brightness, color) {
    let level = if brightness == () { default_brightness } else { to_number(brightness, name) };
    let hsv = color_to_hsv(if color == () { #{ hue: 0, saturation: 100 } } else { color });
    // a part the color leaves out is 0, as JavaScript's `Math.round(null)`
    let hue = if hsv.hue == () { 0 } else { hsv.hue };
    let saturation = if hsv.saturation == () { 0 } else { hsv.saturation };
    data[offset] = (if level < 0 { 0 } else if level > 100 { 100 } else { level }).to_int();
    data.write_uint16_be(math_round(hue), offset + 1);
    data.write_uint16_be(math_round(saturation * 10), offset + 3);
    data
}
