// Nous E13 — Water leakage or shortage sensor with sound alarm
// Port of the zigbee-herdsman-converters definition (src/devices/nous.ts).

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_1di7ujzp" },
    ],
    model: "E13",
    vendor: "Nous",
    description: "Water leakage or shortage sensor with sound alarm",
    extend: [
        tuya::base(),
        tuya::datapoints([
        [1, "water", "trueFalse1"],
        [4, "battery", "raw"],
        [101, "alarm_mode", #{ lookup: #{ water_presence: tuya::enum_(0), water_absence: tuya::enum_(1) } }],
        [102, "water_leak", "trueFalse1"],
        [103, "ringtone", #{ lookup: #{ muted: tuya::enum_(0), tone_1: tuya::enum_(1), tone_2: tuya::enum_(2), tone_3: tuya::enum_(3) } }],
        ]),
    ],
    exposes: [
        e::binary("water", access::STATE, true, false).with_description("Indicates whether the device detects water"),
        e::binary("water_leak", access::STATE, true, false).with_description("Indicates whether the device detected a water leak and the buzzer is ringing"),
        e::enum_("alarm_mode", access::STATE_SET, ["water_presence", "water_absence"]).with_description("When to consider a water leak and sound the alarm").with_category("config"),
        e::enum_("ringtone", access::STATE_SET, ["muted", "tone_1", "tone_2", "tone_3"]).with_description("Selected buzzer ringtone for the alarm").with_category("config"),
        e::numeric("battery", access::STATE).with_unit("%").with_value_min(0).with_value_max(100).with_description("Remaining battery in %, can take up to 24 hours before reported").with_category("diagnostic"),
    ],
});
