// Nova Digital TO-WK-1W/B — Topazio 1 gang switch with socket
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TO-WK-1W/B").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_3xnyj4ga" },
    ],
    model: "TO-WK-1W/B",
    vendor: "Nova Digital",
    description: "Topazio 1 gang switch with socket",
    endpoints: #{ l1: 1, l2: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::enum_("indicator_mode", access::STATE_SET, ["none", "relay", "pos"]).with_description("Controls the indicator LED mode"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::binary("backlight_switch", access::STATE_SET, "ON", "OFF").with_description("Turns the button backlight on or off"),
        e::binary("induction", access::STATE_SET, "ON", "OFF").with_description("Enables/disables capacitive induction for the button"),
        e::enum_("vibration", access::STATE_SET, ["off", "low", "medium", "high"]).with_description("Controls the vibration feedback intensity"),
        e::energy().with_description("Accumulated energy"),
        e::current().with_description("Current"),
        e::power().with_description("Power"),
        e::voltage().with_description("Voltage"),
        e::numeric("countdown_l1", access::STATE_SET).with_unit("s").with_description("Countdown timer for channel 1").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::numeric("countdown_l2", access::STATE_SET).with_unit("s").with_description("Countdown timer for channel 2").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::numeric("inching_l1", access::STATE_SET).with_unit("s").with_description("Inching/pulse duration for channel 1").with_value_min(0).with_value_max(3600).with_value_step(1),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [7, "countdown_l1", "raw"],
            [8, "countdown_l2", "raw"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [15, "indicator_mode", #{ lookup: #{ "none": tuya::enum_(0), "relay": tuya::enum_(1), "pos": tuya::enum_(2) } }],
            [16, "backlight_switch", "onOff"],
            [19, "inching_l1", #{ from: |v, meta| {
                let b = switch type_of(v) { "string" => buffer::from_base64(v), "array" => v, _ => [] };
                if b.len() < 3 { return 0; }
                if b.read_uint8(0) == 1 { b.read_uint16_be(1) } else { 0 }
            }, to: |v, meta| {
                let total = max(0.0, min(3600.0, local::js_or(v, 0.0)));
                let b = buffer::alloc(3);
                b.write_uint8(if total > 0.0 { 1 } else { 0 }, 0);
                b.write_uint16_be(if total > 0.0 { total } else { 1 }, 1);
                b.to_base64()
            } }],
            [20, "energy", "divideBy1000"],
            [21, "current", "divideBy1000"],
            [22, "power", "divideBy10"],
            [23, "voltage", "divideBy10"],
            [101, "induction", "onOff"],
            [102, "vibration", #{ lookup: #{ "off": tuya::enum_(0), "low": tuya::enum_(1), "medium": tuya::enum_(2), "high": tuya::enum_(3) } }],
        ]),
    ],
});
