// Powernity PO-THCO-EAU — Thermostat radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "PO-THCO-EAU").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_tbgecldg" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_tbgecldg" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_tbgecldg" },
    ],
    model: "PO-THCO-EAU",
    vendor: "Powernity",
    description: "Thermostat radiator valve",

    exposes: [
        e::battery(),
        e::child_lock(),
        e::numeric("comfort_temperature", access::STATE_SET).with_unit("°C").with_description("Comfort temperature").with_value_min(0.5).with_value_max(29.5),
        e::numeric("eco_temperature", access::STATE_SET).with_unit("°C").with_description("Eco temperature").with_value_min(0.5).with_value_max(29.5),
        e::numeric("holiday_temperature", access::STATE_SET).with_unit("°C").with_description("Holiday temperature").with_value_min(0.5).with_value_max(29.5),
        e::numeric("auto_temperature", access::STATE_SET).with_unit("°C").with_description("Auto settings temperature").with_value_min(0.5).with_value_max(29.5).with_value_step(0.5),
        e::climate().with_preset(["auto", "manual", "holiday"], "Mode of this device (similar to system_mode)").with_local_temperature_calibration(-5.5, 5.5, 0.1, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_setpoint("current_heating_setpoint", 0.5, 29.5, 0.5, access::STATE_SET),
        e::binary("boost_heating", access::STATE_SET, "ON", "OFF").with_description("Boost Heating: the device will enter the boost heating mode."),
        e::numeric("boost_time", access::STATE_SET).with_unit("s").with_description("Setting minimum 0 - maximum 900 seconds boost time. The boost function is activated. The remaining time for the function will be counted down in seconds ( 900 to 0 ).").with_value_min(0).with_value_max(900),
        e::binary("window_open", access::STATE, "OPEN", "CLOSE").with_description("Window status CLOSE or OPEN "),
        e::numeric("open_window_temperature", access::STATE_SET).with_unit("°C").with_description("Open window temperature").with_value_min(5).with_value_max(25),
        e::numeric("open_window_time", access::STATE_SET).with_unit("minutes").with_description("In the setting time, when the range of indoor temperature changes reaches the set range, the window opening reminder will be displayed").with_value_min(0).with_value_max(60).with_value_step(1),
        e::numeric("error_status", access::STATE).with_description("Error status"),
    ],

    extend: [
        tuya::base(#{ time_start: "2000" }),
        tuya::datapoints([
            [2, "preset", #{ lookup: #{ "auto": tuya::enum_(0), "manual": tuya::enum_(1), "holiday": tuya::enum_(2) } }],
            [16, "current_heating_setpoint", "divideBy2"],
            [24, "local_temperature", "divideBy10"],
            [30, "child_lock", "lockUnlock"],
            [34, "battery", #{ scale: [0, 100, 50, 150] }],
            [101, "comfort_temperature", "divideBy2"],
            [102, "eco_temperature", "divideBy2"],
            [103, "holiday_temperature", "divideBy2"],
            [104, "local_temperature_calibration", "divideBy10"],
            [105, "auto_temperature", "divideBy2"],
            [106, "boost_heating", "onOff"],
            [107, "window_open", "onOff"],
            [116, "open_window_temperature", "divideBy2"],
            [117, "open_window_time", "raw"],
            [118, "boost_time", "countdown"],
        ]),
    ],
});
