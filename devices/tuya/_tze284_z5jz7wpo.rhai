// Tuya _TZE284_z5jz7wpo — Ceiling fan control module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "_TZE284_z5jz7wpo").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_z5jz7wpo" },
    ],
    model: "_TZE284_z5jz7wpo",
    vendor: "Tuya",
    description: "Ceiling fan control module",

    exposes: [
        e::fan().with_state().with_speed(),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "restore"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::numeric("countdown_hours", access::STATE_SET).with_unit("h").with_description("Fan ON time in hours (15 min increments)").with_value_min(0.25).with_value_max(12).with_value_step(0.25),
        e::enum_("light_mode", access::STATE_SET, ["none", "relay", "pos"]),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [2, "countdown_hours", #{ from: |v, meta| js_number(to_fixed(v / 3600.0, 2)), to: |v, meta| { let s = math_round(v * 3600); if s > 43200 { 43200 } else { s } } }],
            [3, "speed", #{ from: |v, meta| (v + 1) * 51, to: |v, meta| {
                let step = math_round(v / 51.0) - 1;
                tuya::enum_((if step > 4 { 4.0 } else if step < 0 { 0.0 } else { step }).to_int())
            } }],
            [11, "power_on_behavior", #{ lookup: #{ "off": tuya::enum_(0), "on": tuya::enum_(1), "restore": tuya::enum_(2) } }],
            [12, "light_mode", #{ lookup: #{ "none": tuya::enum_(0), "relay": tuya::enum_(1), "pos": tuya::enum_(2) } }],
        ]),
    ],
});
