// Nova Digital TO-WK-2W/B — Topazio 2 gang switch with socket
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TO-WK-2W/B").

// convLocal.novaDigitalToWk2InchingFrom: 4 base64 characters per channel (control byte, seconds)
fn inching_from() {
    |v, meta| {
        if v == () { return #{}; }
        let raw = if type_of(v) == "array" { let s = ""; for b in v { s += b.to_char(); } s } else { `${v}` };
        let result = #{};
        let i = 0;
        while i + 4 <= raw.len() {
            let b = buffer::from_base64(raw.sub_string(i, 4));
            i += 4;
            if b.len() < 3 { continue; }
            let control = b.read_uint8(0);
            let seconds = b.read_uint16_be(1);
            let channel = 1;
            let enabled = control == 1;
            if control > 1 {
                // Math.trunc(Math.log2(control)) + 1
                channel = 0;
                let c = control;
                while c > 1 { c = c >> 1; channel += 1; }
                channel += 1;
                enabled = control % 2 == 1;
            }
            if channel == 1 { result.inching_l1 = if enabled { seconds } else { 0 }; }
            if channel == 2 { result.inching_l2 = if enabled { seconds } else { 0 }; }
        }
        result
    }
}
// convLocal.novaDigitalToWk2InchingTo(channel)
fn inching_to(channel) {
    |v, meta| {
        let total = max(0.0, min(3600.0, local::js_or(v, 0.0)));
        let control = if total > 0.0 { 1 } else { 0 };
        if channel != 1 { control += 1 << (channel - 1); }
        let b = buffer::alloc(3);
        b.write_uint8(control, 0);
        b.write_uint16_be(if total > 0.0 { total } else { 1 }, 1);
        b.to_base64()
    }
}

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_exfilann" },
    ],
    model: "TO-WK-2W/B",
    vendor: "Nova Digital",
    description: "Topazio 2 gang switch with socket",
    endpoints: #{ l1: 1, l2: 1, l3: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::numeric("countdown_l1", access::STATE_SET).with_unit("s").with_description("Countdown timer for channel 1").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::numeric("countdown_l2", access::STATE_SET).with_unit("s").with_description("Countdown timer for channel 2").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::numeric("countdown_l3", access::STATE_SET).with_unit("s").with_description("Countdown timer for channel 3").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::enum_("indicator_mode", access::STATE_SET, ["none", "relay", "pos"]).with_description("Controls the indicator LED mode"),
        e::binary("backlight_switch", access::STATE_SET, "ON", "OFF").with_description("Turns the button backlight on or off"),
        e::numeric("inching_l1", access::STATE_SET).with_unit("s").with_description("Inching/pulse duration for channel 1").with_value_min(0).with_value_max(3600).with_value_step(1),
        e::numeric("inching_l2", access::STATE_SET).with_unit("s").with_description("Inching/pulse duration for channel 2").with_value_min(0).with_value_max(3600).with_value_step(1),
        e::energy().with_description("Accumulated energy"),
        e::current().with_description("Current"),
        e::power().with_description("Power"),
        e::voltage().with_description("Voltage"),
        e::binary("induction", access::STATE_SET, "ON", "OFF").with_description("Enables/disables capacitive induction for the button"),
        e::enum_("vibration", access::STATE_SET, ["off", "low", "medium", "high"]).with_description("Controls the vibration feedback intensity"),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [3, "state_l3", "onOff"],
            [7, "countdown_l1", "raw"],
            [8, "countdown_l2", "raw"],
            [9, "countdown_l3", "raw"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [15, "indicator_mode", #{ lookup: #{ "none": tuya::enum_(0), "relay": tuya::enum_(1), "pos": tuya::enum_(2) } }],
            [16, "backlight_switch", "onOff"],
            [19, (), #{ from: inching_from() }],
            [19, "inching_l1", #{ to: inching_to(1) }],
            [19, "inching_l2", #{ to: inching_to(2) }],
            [20, "energy", "divideBy1000"],
            [21, "current", "divideBy1000"],
            [22, "power", "divideBy10"],
            [23, "voltage", "divideBy10"],
            [101, "induction", "onOff"],
            [102, "vibration", #{ lookup: #{ "off": tuya::enum_(0), "low": tuya::enum_(1), "medium": tuya::enum_(2), "high": tuya::enum_(3) } }],
        ]),
    ],
});
