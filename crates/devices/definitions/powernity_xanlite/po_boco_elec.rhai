// Powernity / Xanlite PO-BOCO-ELEC — Pilot wire heating module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "PO-BOCO-ELEC").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_d6i25bwg" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_3q3maeoo" },
    ],
    model: "PO-BOCO-ELEC",
    vendor: "Powernity / Xanlite",
    description: "Pilot wire heating module",

    exposes: [
        e::climate().with_preset(["manual", "auto", "holiday"], "Mode of this device (similar to system_mode)").with_local_temperature(access::STATE, "Current temperature measured on the device").with_setpoint("occupied_heating_setpoint", 0, 20, 1, access::STATE_SET).with_local_temperature_calibration(-5.5, 5.5, 0.5, access::STATE_SET).with_system_mode(["off", "heat", "auto"], access::STATE_SET, "Only for Homeassistant"),
        e::enum_("auto_mode", access::STATE_SET, ["off", "antifrost", "eco", "comfort_-2", "comfort_-1", "comfort"]).with_description("Auto Mode"),
        e::enum_("manual_mode", access::STATE_SET, ["off", "antifrost", "eco", "comfort_-2", "comfort_-1", "comfort"]).with_description("Manual Mode"),
        tuya::exposes::frost_protection(),
        e::humidity(),
        e::child_lock(),
        e::window_detection(),
        e::enum_("window_opening_mode", access::STATE_SET, ["off", "antifrost", "eco", "comfort_-2", "comfort_-1", "comfort"]).with_description("Window Opening Mode"),
        e::numeric("window_opening_mode_duration", access::STATE_SET).with_unit("min").with_description("Duration of the window opening mode").with_value_min(1).with_value_max(90),
        tuya::exposes::temperature_unit(),
        e::binary("boost_heating", access::STATE_SET, "ON", "OFF").with_description("Boost Heating: the device will enter the boost heating mode.").with_category("config"),
        e::numeric("boost_timeset_countdown", access::STATE).with_unit("s").with_description("The remaining time for the function will be counted down in seconds ( 900 to 0 ) when the boost heating is activated.").with_value_min(0).with_value_max(900),
        e::numeric("power_rating", access::STATE_SET).with_unit("kWh").with_description("How much power is the heater rated to. Entering a value will allow the Thermostat to record a value of power usage that can be checked under settings on the physical Thermostat").with_category("config").with_value_min(10).with_value_max(10000).with_value_step(10),
        e::numeric("energy_consumed", access::STATE).with_unit("kWh").with_description("Consumed energy"),
        e::enum_("mode_switching", access::STATE_SET, ["four_modes", "six_modes"]).with_description("Choose the number of mode your heater supports.").with_category("config"),
        e::text("schedule_monday", access::STATE_SET).with_description("Schedule for the auto mode. Can be defined in the following format: `mode / hours:minutes / mode`. For example: `comfort / 06:00 / eco / 12:00 / off`. Note: Minutes can only be set by multiple of 5. Your limited to 9 modes max."),
        e::text("schedule_tuesday", access::STATE_SET).with_description("Schedule for the auto mode. Can be defined in the following format: `mode / hours:minutes / mode`. For example: `comfort / 06:00 / eco / 12:00 / off`. Note: Minutes can only be set by multiple of 5. Your limited to 9 modes max."),
        e::text("schedule_wednesday", access::STATE_SET).with_description("Schedule for the auto mode. Can be defined in the following format: `mode / hours:minutes / mode`. For example: `comfort / 06:00 / eco / 12:00 / off`. Note: Minutes can only be set by multiple of 5. Your limited to 9 modes max."),
        e::text("schedule_thursday", access::STATE_SET).with_description("Schedule for the auto mode. Can be defined in the following format: `mode / hours:minutes / mode`. For example: `comfort / 06:00 / eco / 12:00 / off`. Note: Minutes can only be set by multiple of 5. Your limited to 9 modes max."),
        e::text("schedule_friday", access::STATE_SET).with_description("Schedule for the auto mode. Can be defined in the following format: `mode / hours:minutes / mode`. For example: `comfort / 06:00 / eco / 12:00 / off`. Note: Minutes can only be set by multiple of 5. Your limited to 9 modes max."),
        e::text("schedule_saturday", access::STATE_SET).with_description("Schedule for the auto mode. Can be defined in the following format: `mode / hours:minutes / mode`. For example: `comfort / 06:00 / eco / 12:00 / off`. Note: Minutes can only be set by multiple of 5. Your limited to 9 modes max."),
        e::text("schedule_sunday", access::STATE_SET).with_description("Schedule for the auto mode. Can be defined in the following format: `mode / hours:minutes / mode`. For example: `comfort / 06:00 / eco / 12:00 / off`. Note: Minutes can only be set by multiple of 5. Your limited to 9 modes max."),
        e::text("holiday_start_stop", access::STATE_SET).with_description("The holiday mode will automatically start at the set time starting point and run the holiday mode. Can be defined in the following format: `startYear/startMonth/startDay startHours:startMinutes | endYear/endMonth/endDay endHours:endMinutes  | mode`. For example: `2024/12/12 09:00 | 2024/12/14 10:00 | comfort`Note: You cannot set an interval superior at 255 hours. The end date minutes will be ignore."),
        e::binary("reset_consumption", access::STATE_SET, "ON", "OFF").with_description("Reset energy consumption to zero").with_category("config"),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            // herdsman sends the setpoint itself too, to a datapoint `null` (0 on the wire)
            [0, "occupied_heating_setpoint", #{ to: |v, meta| {
                pilot_wire_heat(v, meta) + [tuya::send_dp(0, tuya::DP_VALUE, v, #{ seq: 1 })]
            } }],
            [2, "preset", #{ lookup: #{ "auto": tuya::enum_(0), "manual": tuya::enum_(1), "holiday": tuya::enum_(2) } }],
            [0, "system_mode", #{ to: |v, meta| switch v {
                "off" => [pilot_wire(2, 1, 1), pilot_wire(127, 5, 1)],
                "heat" => pilot_wire_heat(meta.state.occupied_heating_setpoint, meta),
                "auto" => [pilot_wire(2, 0, 1)],
            } }],
            [8, "humidity", "raw"],
            [11, "energy_consumed", "raw"],
            [16, "local_temperature", "divideBy10"],
            [39, "child_lock", "lockUnlock"],
            [46, "temperature_unit", "temperatureUnitEnum"],
            [101, "local_temperature_calibration", "divideBy10"],
            [108, "boost_heating", "onOff"],
            [114, "schedule_monday", #{ pilot_wire_schedule_day: 1 }],
            [115, "schedule_tuesday", #{ pilot_wire_schedule_day: 2 }],
            [116, "schedule_wednesday", #{ pilot_wire_schedule_day: 3 }],
            [117, "schedule_thursday", #{ pilot_wire_schedule_day: 4 }],
            [118, "schedule_friday", #{ pilot_wire_schedule_day: 5 }],
            [119, "schedule_saturday", #{ pilot_wire_schedule_day: 6 }],
            [120, "schedule_sunday", #{ pilot_wire_schedule_day: 7 }],
            [123, "boost_timeset_countdown", "raw"],
            [126, "auto_mode", #{ lookup: #{ "off": tuya::enum_(5), "antifrost": tuya::enum_(4), "eco": tuya::enum_(3), "comfort_-2": tuya::enum_(2), "comfort_-1": tuya::enum_(1), "comfort": tuya::enum_(0) } }],
            [127, "manual_mode", #{ lookup: #{ "off": tuya::enum_(5), "antifrost": tuya::enum_(4), "eco": tuya::enum_(3), "comfort_-2": tuya::enum_(2), "comfort_-1": tuya::enum_(1), "comfort": tuya::enum_(0) } }],
            [136, "frost_protection", "onOff"],
            [138, "window_detection", "onOff"],
            [139, "window_opening_mode", #{ lookup: #{ "off": tuya::enum_(5), "antifrost": tuya::enum_(4), "eco": tuya::enum_(3), "comfort_-2": tuya::enum_(2), "comfort_-1": tuya::enum_(1), "comfort": tuya::enum_(0) } }],
            [140, "window_opening_mode_duration", "raw"],
            [141, "reset_consumption", "onOff"],
            [142, "power_rating", "raw"],
            [143, "holiday_start_stop", "PO_BOCO_ELEC_holiday"],
            [144, "mode_switching", #{ lookup: #{ "four_modes": tuya::enum_(0), "six_modes": tuya::enum_(1) } }],
        ]),
    ],
});

fn pilot_wire(dp, value, seq) { tuya::send_dp(dp, tuya::DP_ENUM, value, #{ seq: seq }) }

// The manual mode (datapoint 2) and the pilot wire order (datapoint 127) of a setpoint
fn pilot_wire_heat(setpoint, meta) {
    let temperature = setpoint;
    if meta.state.temperature_unit == "fahrenheit" && is_number(setpoint) {
        temperature = (setpoint - 32) * 5 / 9.0;
    }
    let actions = [pilot_wire(2, 1, 1)];
    if temperature == 0 {
        actions.push(pilot_wire(127, 5, 3));  // off
    } else if temperature < 16 {
        actions.push(pilot_wire(127, 4, 3));  // antifrost
    } else if temperature >= 19 {
        actions.push(pilot_wire(127, 0, 1));  // comfort
    } else if meta.state.mode_switching == 1 {
        // herdsman compares with the number, the state holds "four_modes" / "six_modes"
        if temperature == 17 { actions.push(pilot_wire(127, 2, 1)); }  // comfort-2
        if temperature == 18 { actions.push(pilot_wire(127, 1, 1)); }  // comfort-1
    } else {
        actions.push(pilot_wire(127, 3, 1));  // eco
    }
    actions
}
