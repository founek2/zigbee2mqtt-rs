// Novato ZAS-01P — Smart siren with night light
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZAS-01P").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE20C_ycab9txf" },
    ],
    model: "ZAS-01P",
    vendor: "Novato",
    description: "Smart siren with night light",

    exposes: [
        e::enum_("alarm_state", access::STATE_SET, ["normal", "alarm_sound", "alarm_light", "alarm_sound_light"]).with_description("Trigger the alarm (sound, light or both) for the configured duration, or stop it with 'normal'"),
        e::enum_("volume", access::STATE_SET, ["low", "medium", "high"]).with_description("Alarm volume"),
        e::numeric("duration", access::STATE_SET).with_unit("s").with_description("How long the alarm sounds for when triggered").with_value_min(10).with_value_max(1800).with_value_step(1),
        e::enum_("melody", access::STATE_SET, ["doorbell", "alarm_1", "alarm_2", "alarm_clock", "notification", "countdown", "emergency_button", "fall_detected", "equipment_moved", "carbon_dioxide", "circuit_breaker", "door_open", "window_open", "air_quality", "motion_detected", "person_detected", "camera", "vibration", "ambient_temperature", "target_temperature_reached", "heating", "water_level_alarm", "valve_closed", "scheduled_task", "door_lock_alarm", "smoke_alarm", "gas_alarm", "low_battery", "water_leak_alarm", "device_offline", "alarm_system_disarmed", "alarm_system_armed"]).with_description("Alarm melody"),
        e::binary("night_light", access::STATE_SET, "ON", "OFF").with_description("Night light"),
        e::enum_("light_mode", access::STATE_SET, ["breathing", "red_flash", "white"]).with_description("Light mode"),
    ],

    extend: [
        tuya::base(#{ query_on_configure: true, query_on_device_announce: true }),
        tuya::datapoints([
            [1, "alarm_state", #{ lookup: #{ "alarm_sound": tuya::enum_(0), "alarm_light": tuya::enum_(1), "alarm_sound_light": tuya::enum_(2), "normal": tuya::enum_(3) } }],
            [5, "volume", #{ lookup: #{ "low": tuya::enum_(0), "medium": tuya::enum_(1), "high": tuya::enum_(2) } }],
            [7, "duration", "raw"],
            [21, "melody", #{ lookup: #{ "doorbell": tuya::enum_(0), "alarm_1": tuya::enum_(1), "alarm_2": tuya::enum_(2), "alarm_clock": tuya::enum_(3), "notification": tuya::enum_(4), "countdown": tuya::enum_(5), "emergency_button": tuya::enum_(6), "fall_detected": tuya::enum_(7), "equipment_moved": tuya::enum_(8), "carbon_dioxide": tuya::enum_(9), "circuit_breaker": tuya::enum_(10), "door_open": tuya::enum_(11), "window_open": tuya::enum_(12), "air_quality": tuya::enum_(13), "motion_detected": tuya::enum_(14), "person_detected": tuya::enum_(15), "camera": tuya::enum_(16), "vibration": tuya::enum_(17), "ambient_temperature": tuya::enum_(18), "target_temperature_reached": tuya::enum_(19), "heating": tuya::enum_(20), "water_level_alarm": tuya::enum_(21), "valve_closed": tuya::enum_(22), "scheduled_task": tuya::enum_(23), "door_lock_alarm": tuya::enum_(24), "smoke_alarm": tuya::enum_(25), "gas_alarm": tuya::enum_(26), "low_battery": tuya::enum_(27), "water_leak_alarm": tuya::enum_(28), "device_offline": tuya::enum_(29), "alarm_system_disarmed": tuya::enum_(30), "alarm_system_armed": tuya::enum_(31) } }],
            [22, "night_light", "onOff"],
            [23, "light_mode", #{ lookup: #{ "breathing": tuya::enum_(0), "red_flash": tuya::enum_(1), "white": tuya::enum_(2) } }],
        ]),
    ],
});
