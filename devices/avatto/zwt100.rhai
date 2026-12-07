// AVATTO ZWT100 — Zigbee Thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/avatto.ts, "ZWT100").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_aaeaifez" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_aaeaifez" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_aaeaifez" },
    ],
    model: "ZWT100",
    vendor: "AVATTO",
    description: "Zigbee Thermostat",

    exposes: [
        e::binary("state", access::STATE_SET, "ON", "OFF").with_description("On/off state of the device."),
        e::climate().with_setpoint("current_heating_setpoint", 5, 95, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-9.9, 9.9, 0.1, access::STATE_SET).with_running_state(["idle", "heat"], access::STATE, "The current running state"),
        e::enum_("mode", access::STATE_SET, ["manual", "program", "temporary"]).with_description("Mode"),
        e::child_lock(),
        e::text("fault", access::STATE).with_description("Fault status"),
        e::numeric("upper_temperature_limit", access::STATE_SET).with_unit("°C").with_description("Upper temperature limit").with_value_min(15).with_value_max(95).with_value_step(1),
        e::binary("frost_protection", access::STATE_SET, "ON", "OFF").with_description("When the room temperature is lower than 5 ℃, the valve opens; when the temperature rises to 8 ℃, the valve closes."),
        e::enum_("work_days", access::STATE_SET, ["two-day weekend", "single day off", "no rest", "turn off programming"]).with_description("Holiday option and turn off weekly programming."),
        e::binary("sound", access::STATE_SET, "ON", "OFF"),
        e::enum_("sensor_selection", access::STATE_SET, ["in", "out", "all"]).with_description("Select sensors for temperature measurement."),
        e::numeric("temperature_variation", access::STATE_SET).with_unit("°C").with_description("Temperature difference setting for heating activation").with_value_min(0.5).with_value_max(10).with_value_step(0.5),
        e::numeric("sensor_temperature_limit", access::STATE_SET).with_unit("°C").with_description("Temperature limit for sensors").with_value_min(25).with_value_max(95).with_value_step(1),
        e::composite("weekly_schedule", "weekly_schedule", access::STATE_SET).with_description("Time-temperature schedule: 6 workday periods + 2 weekend periods").with_feature(e::numeric("workday_hour_1", access::STATE_SET).with_description("Hour of workday period 1").with_value_min(0).with_value_max(23)).with_feature(e::numeric("workday_minute_1", access::STATE_SET).with_description("Minute of workday period 1").with_value_min(0).with_value_max(59)).with_feature(e::numeric("workday_temp_1", access::STATE_SET).with_unit("°C").with_description("Target temperature of workday period 1").with_value_min(5).with_value_max(95).with_value_step(0.5)).with_feature(e::numeric("workday_hour_2", access::STATE_SET).with_description("Hour of workday period 2").with_value_min(0).with_value_max(23)).with_feature(e::numeric("workday_minute_2", access::STATE_SET).with_description("Minute of workday period 2").with_value_min(0).with_value_max(59)).with_feature(e::numeric("workday_temp_2", access::STATE_SET).with_unit("°C").with_description("Target temperature of workday period 2").with_value_min(5).with_value_max(95).with_value_step(0.5)).with_feature(e::numeric("workday_hour_3", access::STATE_SET).with_description("Hour of workday period 3").with_value_min(0).with_value_max(23)).with_feature(e::numeric("workday_minute_3", access::STATE_SET).with_description("Minute of workday period 3").with_value_min(0).with_value_max(59)).with_feature(e::numeric("workday_temp_3", access::STATE_SET).with_unit("°C").with_description("Target temperature of workday period 3").with_value_min(5).with_value_max(95).with_value_step(0.5)).with_feature(e::numeric("workday_hour_4", access::STATE_SET).with_description("Hour of workday period 4").with_value_min(0).with_value_max(23)).with_feature(e::numeric("workday_minute_4", access::STATE_SET).with_description("Minute of workday period 4").with_value_min(0).with_value_max(59)).with_feature(e::numeric("workday_temp_4", access::STATE_SET).with_unit("°C").with_description("Target temperature of workday period 4").with_value_min(5).with_value_max(95).with_value_step(0.5)).with_feature(e::numeric("workday_hour_5", access::STATE_SET).with_description("Hour of workday period 5").with_value_min(0).with_value_max(23)).with_feature(e::numeric("workday_minute_5", access::STATE_SET).with_description("Minute of workday period 5").with_value_min(0).with_value_max(59)).with_feature(e::numeric("workday_temp_5", access::STATE_SET).with_unit("°C").with_description("Target temperature of workday period 5").with_value_min(5).with_value_max(95).with_value_step(0.5)).with_feature(e::numeric("workday_hour_6", access::STATE_SET).with_description("Hour of workday period 6").with_value_min(0).with_value_max(23)).with_feature(e::numeric("workday_minute_6", access::STATE_SET).with_description("Minute of workday period 6").with_value_min(0).with_value_max(59)).with_feature(e::numeric("workday_temp_6", access::STATE_SET).with_unit("°C").with_description("Target temperature of workday period 6").with_value_min(5).with_value_max(95).with_value_step(0.5)).with_feature(e::numeric("weekend_hour_1", access::STATE_SET).with_description("Hour of weekend period 1").with_value_min(0).with_value_max(23)).with_feature(e::numeric("weekend_minute_1", access::STATE_SET).with_description("Minute of weekend period 1").with_value_min(0).with_value_max(59)).with_feature(e::numeric("weekend_temp_1", access::STATE_SET).with_unit("°C").with_description("Target temperature of weekend period 1").with_value_min(5).with_value_max(95).with_value_step(0.5)).with_feature(e::numeric("weekend_hour_2", access::STATE_SET).with_description("Hour of weekend period 2").with_value_min(0).with_value_max(23)).with_feature(e::numeric("weekend_minute_2", access::STATE_SET).with_description("Minute of weekend period 2").with_value_min(0).with_value_max(59)).with_feature(e::numeric("weekend_temp_2", access::STATE_SET).with_unit("°C").with_description("Target temperature of weekend period 2").with_value_min(5).with_value_max(95).with_value_step(0.5)),
        e::enum_("backlight", access::STATE_SET, ["off", "micro light", "medium light", "high light"]).with_description("The backlight brightness."),
        e::binary("direction_mode", access::STATE_SET, "ON", "OFF").with_description("ON: secondary_reversal, OFF: primary_reversal"),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true }),
        tuya::datapoints([
            [1, "state", "onOff"],
            [2, "current_heating_setpoint", "divideBy10"],
            [3, "local_temperature", "divideBy10"],
            [4, "mode", #{ lookup: #{ "manual": tuya::enum_(0), "program": tuya::enum_(1), "temporary": tuya::enum_(2) } }],
            [9, "child_lock", "lockUnlock"],
            [11, "fault", #{ from: |v, meta| {
                if v == 0 { return "No faults"; }
                let names = ["Sensor fault", "Motor fault", "Heating fault"];
                let faults = "";
                for i in 0..names.len() {
                    if (v & (1 << i)) != 0 { faults += if faults == "" { names[i] } else { ", " + names[i] }; }
                }
                faults
            } }],
            [15, "upper_temperature_limit", "divideBy10"],
            [19, "local_temperature_calibration", "divideBy10"],
            [101, "running_state", #{ lookup: #{ "idle": tuya::enum_(0), "heat": tuya::enum_(1) } }],
            [102, "frost_protection", "onOff"],
            [103, "reset", "onOff"],
            [104, "work_days", #{ lookup: #{ "turn off programming": tuya::enum_(0), "two-day weekend": tuya::enum_(1), "single day off": tuya::enum_(2), "no rest": tuya::enum_(3) } }],
            [105, "sound", "onOff"],
            [106, "sensor_selection", #{ lookup: #{ "in": tuya::enum_(0), "out": tuya::enum_(1), "all": tuya::enum_(2) } }],
            [107, "temperature_variation", "divideBy10"],
            [108, "sensor_temperature_limit", "raw"],
            [109, "weekly_schedule", #{ from: |v, meta| {
                let result = #{};
                for i in 1..=6 {
                    let o = (i - 1) * 4;
                    result[`workday_hour_${i}`] = v.read_uint8(o);
                    result[`workday_minute_${i}`] = v.read_uint8(o + 1);
                    result[`workday_temp_${i}`] = v.read_uint16_be(o + 2) / 10.0;
                }
                for i in 1..=2 {
                    let o = (6 + i - 1) * 4;
                    result[`weekend_hour_${i}`] = v.read_uint8(o);
                    result[`weekend_minute_${i}`] = v.read_uint8(o + 1);
                    result[`weekend_temp_${i}`] = v.read_uint16_be(o + 2) / 10.0;
                }
                result
            }, to: |v, meta| {
                let b = buffer::alloc(32);
                for day in [["workday", 6, 0], ["weekend", 2, 6]] {
                    for i in 1..=day[1] {
                        let o = (day[2] + i - 1) * 4;
                        let field = |name| { let x = v[`${day[0]}_${name}_${i}`]; if x == () { 0 } else { x } };
                        b.write_uint8(field.call("hour"), o);
                        b.write_uint8(field.call("minute"), o + 1);
                        b.write_uint16_be(math_round(field.call("temp") * 10.0), o + 2);
                    }
                }
                b
            } }],
            [110, "backlight", #{ lookup: #{ "off": tuya::enum_(0), "micro light": tuya::enum_(1), "medium light": tuya::enum_(2), "high light": tuya::enum_(3) } }],
            [111, "direction_mode", "onOff"],
        ]),
    ],
});
