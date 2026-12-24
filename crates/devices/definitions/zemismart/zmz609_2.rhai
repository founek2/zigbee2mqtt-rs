// Zemismart ZMZ609-2 — Zigbee neutral touchscreen switch 2 gang with power monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "ZMZ609-2").

// A gang's name: 0x00, the length (uint16, big endian), then the UTF-8 bytes; a value without
// that header is the text itself. Trailing NULs are dropped.
fn name_from(v) {
    let buffer = buffer::from(v);
    let text = if buffer.len() >= 3 && buffer[0] == 0 {
        let declared = buffer.read_uint16_be(1);
        buffer.extract(3, declared).to_utf8()
    } else {
        buffer.to_utf8()
    };
    while text.ends_with("\x00") { text.pop(); }
    text
}

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_o409r73p" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_o409r73p" },
    ],
    model: "ZMZ609-2",
    vendor: "Zemismart",
    description: "Zigbee neutral touchscreen switch 2 gang with power monitoring",
    endpoints: #{ l1: 1, l2: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::numeric("countdown_l1", access::STATE_SET).with_unit("s").with_description("Countdown for gang 1").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::numeric("countdown_l2", access::STATE_SET).with_unit("s").with_description("Countdown for gang 2").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l1"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l2"),
        e::binary("radar_switch", access::STATE_SET, "ON", "OFF").with_description("Radar switch"),
        e::child_lock(),
        e::numeric("backlight", access::STATE_SET).with_unit("%").with_description("Backlight brightness").with_value_min(0).with_value_max(100).with_value_step(1),
        e::enum_("radar_distance", access::STATE_SET, ["short", "medium_short", "medium", "medium_long", "long"]).with_description("Radar distance"),
        e::enum_("screen_off_time", access::STATE_SET, ["none", "10", "20", "30", "45", "60"]).with_description("Screen off time"),
        e::text("name", access::STATE_SET).with_description("Display name for gang 1").with_endpoint("l1"),
        e::text("name", access::STATE_SET).with_description("Display name for gang 2").with_endpoint("l2"),
        e::energy(),
        e::current(),
        e::power(),
        e::voltage(),
    ],

    from_zigbee: [
        // the screen's raw frames publish nothing
        #{ cluster: "57344", types: ["raw"], convert: |msg, meta| () },
    ],

    extend: [
        tuya::base(#{ time_start: "1970", force_time_updates: true, query_on_configure: true }),
        tuya::weather_forecast(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [7, "countdown_l1", "countdown"],
            [8, "countdown_l2", "countdown"],
            [13, (), #{ from: |v, meta| () }],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [16, "radar_switch", "onOff"],
            [20, "energy", "divideBy1000"],
            [21, "current", "divideBy1000"],
            [22, "power", "divideBy10"],
            [23, "voltage", "divideBy10"],
            [29, "power_on_behavior_l1", "powerOnBehaviorEnum"],
            [30, "power_on_behavior_l2", "powerOnBehaviorEnum"],
            [101, "child_lock", "onOff"],
            [102, "backlight", "raw"],
            [104, "radar_distance", #{ lookup: #{ "short": tuya::enum_(0), "medium_short": tuya::enum_(1), "medium": tuya::enum_(2), "medium_long": tuya::enum_(3), "long": tuya::enum_(4) } }],
            [105, "name_l1", #{ to: |v, meta| {
                let bytes = buffer::from_utf8(js_text(if v == () { "" } else { v }));
                let n = bytes.len();
                [0, (n >> 8) & 0xff, n & 0xff] + bytes
            }, from: |v, meta| name_from(v) }],
            [106, "name_l2", #{ to: |v, meta| {
                let bytes = buffer::from_utf8(js_text(if v == () { "" } else { v }));
                let n = bytes.len();
                [0, (n >> 8) & 0xff, n & 0xff] + bytes
            }, from: |v, meta| name_from(v) }],
            [111, "screen_off_time", #{ lookup: #{ "10": tuya::enum_(1), "20": tuya::enum_(2), "30": tuya::enum_(3), "45": tuya::enum_(4), "60": tuya::enum_(5), "none": tuya::enum_(0) } }],
            [112, (), #{ from: |v, meta| () }],
            [113, (), #{ from: |v, meta| () }],
        ]),
    ],
});
