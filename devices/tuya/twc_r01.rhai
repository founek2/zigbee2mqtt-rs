// THALEOS TWC-R01 — Smart thermostat for electric heater with pilot wire
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TWC-R01").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ilzkxrav" },
    ],
    model: "TWC-R01",
    vendor: "THALEOS",
    description: "Smart thermostat for electric heater with pilot wire",

    exposes: [
        e::enum_("pilot_wire_mode", access::ALL, ["comfort", "eco", "antifrost", "off", "comfort_1", "comfort_2"]).with_description("Controls the target temperature of the heater, with respect to the temperature set on that heater. Possible values: comfort (target temperature = heater set temperature) eco (target temperature = heater set temperature - 3.5°C), frost_protection (target temperature = 7 to 8°C), off (heater stops heating), and the less commonly used comfort_-1 (target temperature = heater set temperature - 1°C), comfort_-2 (target temperature = heater set temperature - 2°C),."),
        e::numeric("local_temperature", access::STATE_GET).with_unit("°C").with_description("Current temperature measured on the device"),
        e::numeric("local_temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Set temperature calibration").with_value_min(-8).with_value_max(8).with_value_step(0.5),
        e::binary("eco_mode", access::STATE_SET, "ON", "OFF").with_description("Enables/disables the weekly program."),
        e::binary("open_window", access::STATE_SET, "ON", "OFF").with_description("Enables/disables the status on the device"),
        e::numeric("open_window_temperature", access::STATE_SET).with_unit("°C").with_description("Open window temperature").with_value_min(0).with_value_max(35),
        e::power(),
        e::voltage(),
        e::current(),
        e::energy(),
        e::numeric("energy_today", access::STATE).with_unit("kWh").with_description("Energy consumed today"),
        e::numeric("energy_yesterday", access::STATE).with_unit("kWh").with_description("Energy consumed yesterday"),
        e::binary("device_mode_type", access::STATE_SET, "ON", "OFF").with_description("Set pilot wire mode to 6 modes (includes comfort 1 & 2)."),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [2, "pilot_wire_mode", #{ lookup: #{ "comfort": tuya::enum_(0), "eco": tuya::enum_(1), "antifrost": tuya::enum_(2), "off": tuya::enum_(3), "comfort_1": tuya::enum_(4), "comfort_2": tuya::enum_(5) } }],
            [11, "power", "divideBy10"],
            [16, "local_temperature", "divideBy10"],
            [19, "local_temperature_calibration", "raw"],
            [20, "fault", "raw"],
            [40, "eco_mode", "onOff"],
            [101, "week_program", "raw"],
            [102, "work_state", "raw"],
            [103, "week_program_1", "raw"],
            [104, "week_program_2", "raw"],
            [105, "week_program_3", "raw"],
            [106, "week_program_4", "raw"],
            [107, "week_program_5", "raw"],
            [108, "week_program_6", "raw"],
            [109, "week_program_7", "raw"],
            [110, "open_window", "onOff"],
            [111, "open_window_temperature", "raw"],
            [112, "window_time", "raw"],
            [113, "window_timeout", "raw"],
            [114, "device_mode_type", "onOff"],
            [115, "voltage", "divideBy10"],
            [116, "current", "divideBy10"],
            [117, "energy", "divideBy10"],
            [119, "energy_today", "divideBy10"],
            [120, "energy_yesterday", "divideBy10"],
        ]),
    ],
});
