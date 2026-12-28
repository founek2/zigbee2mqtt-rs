// Tuya TS0601_smart_temperature_switch — Smart temperature switch with manual and automatic modes: heating & cooling
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_smart_temperature_switch").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_roujjevx" },
    ],
    model: "TS0601_smart_temperature_switch",
    vendor: "Tuya",
    description: "Smart temperature switch with manual and automatic modes: heating & cooling",

    exposes: [
        e::numeric("temperature_c", access::STATE).with_unit("℃").with_description("Measured temperature in ℃. Device reports it only when it set ℃ unit.").with_category("diagnostic"),
        e::numeric("temperature_f", access::STATE).with_unit("℉").with_description("Measured temperature in ℉").with_category("diagnostic"),
        e::switch_().with_description("Turn on/off device connected to output"),
        e::binary("autowork", access::ALL, "ON", "OFF").with_description("Turn on automatic mode to control constant temperature").with_category("config"),
        e::enum_("work_mode", access::ALL, ["heating", "cooling"]).with_description("\n                Heating: switch is turned ON until temperature will increase to setpoint (then will turn OFF). When temperature will go down below set temperature range, switch will turn ON again.\n                Cooling: switch is turned ON until temperature will decrease to setpoint (then will turn OFF). When temperature will go up above set temperature range, switch will turn ON again.\n            ").with_category("config"),
        tuya::exposes::temperature_unit().with_access(access::ALL).with_category("config"),
        e::numeric("temperature_c_setpoint", access::ALL).with_unit("℃").with_description("Temperature ℃ set point").with_category("config").with_value_min(-20).with_value_max(102).with_value_step(0.5),
        e::numeric("temperature_f_setpoint", access::ALL).with_unit("℉").with_description("Temperature ℉ set point").with_category("config").with_value_min(-4).with_value_max(221).with_value_step(0.5),
        e::numeric("temperature_range", access::ALL).with_description("The delta between temperature setpoint and measured temperature to trigger heating or cooling").with_category("config").with_value_min(1).with_value_max(9).with_value_step(0.5),
        e::numeric("temperature_calibration", access::STATE_SET).with_unit("℉").with_description("Temperature calibration always in ℉").with_category("config").with_value_min(-9).with_value_max(9).with_value_step(1),
        e::binary("cooling_delay_switch", access::ALL, "ON", "OFF").with_description("Turn on cooling mode delay").with_category("config"),
        e::numeric("cooling_delay", access::ALL).with_unit("m").with_description("Delay to turn on - only for cooling mode").with_category("config").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("countdown", access::ALL).with_unit("s").with_description("Countdown to turn device on/off after a certain time").with_category("config").with_value_min(0).with_value_max(86400).with_value_step(1),
        e::list("schedules", access::SET, e::composite("schedule", "schedule", access::SET).with_feature(e::binary("enabled", access::SET, true, false).with_description("Enable schedule")).with_feature(e::enum_("work_mode", access::SET, ["heating", "cooling"])).with_feature(e::numeric("temperature_f", access::SET).with_unit("℉").with_description("Target temperature in ℉")).with_feature(e::composite("start", "start", access::SET).with_feature(e::numeric("hour", access::SET).with_value_min(0).with_value_max(23).with_value_step(1)).with_feature(e::numeric("minute", access::SET).with_value_min(0).with_value_max(59).with_value_step(1))).with_feature(e::composite("end", "end", access::SET).with_feature(e::numeric("hour", access::SET).with_value_min(0).with_value_max(23).with_value_step(1)).with_feature(e::numeric("minute", access::SET).with_value_min(0).with_value_max(59).with_value_step(1))).with_feature(e::composite("week_days", "week_days", access::SET).with_feature(e::binary("sunday", access::SET, true, false)).with_feature(e::binary("monday", access::SET, true, false)).with_feature(e::binary("tuesday", access::SET, true, false)).with_feature(e::binary("wednesday", access::SET, true, false)).with_feature(e::binary("thursday", access::SET, true, false)).with_feature(e::binary("friday", access::SET, true, false)).with_feature(e::binary("saturday", access::SET, true, false)))).with_length_max(3).with_description("Schedules for automatic mode work at certain week day and time").with_category("config"),
    ],

    extend: [
        tuya::base(#{ time_start: "1970", query_on_device_announce: true, query_on_configure: true }),
        tuya::datapoints([
            [2, "state", "onOffNotStrict"],
            [4, "countdown", "countdown"],
            [7, "schedules", "thermostatSchedule"],
            [8, "work_mode", #{ lookup: #{ "heating": tuya::enum_(0), "cooling": tuya::enum_(2) } }],
            [9, "autowork", "onOffNotStrict"],
            [20, "temperature_unit", "temperatureUnitEnum"],
            [21, "temperature_f_setpoint", "divideBy10"],
            [22, "temperature_c_setpoint", "divideBy10"],
            [27, "temperature_c", "divideBy10"],
            [28, "temperature_f", "divideBy10"],
            [29, "temperature_range", "divideBy10"],
            [30, "temperature_calibration", "raw"],
            [55, "cooling_delay", "raw"],
            [56, "cooling_delay_switch", "onOffNotStrict"],
        ]),
    ],
});
