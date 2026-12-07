// Moes ZHT-002 — ZHT series thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZHT-002").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_xalsoe3m" },
    ],
    model: "ZHT-002",
    vendor: "Moes",
    description: "ZHT series thermostat",

    exposes: [
        e::binary("state", access::STATE_SET, "ON", "OFF").with_description("Turn the thermostat ON/OFF"),
        e::child_lock(),
        e::enum_("schedule_mode", access::STATE_SET, ["manual", "auto"]).with_description("Manual = Manual or Schedule = Auto"),
        e::binary("eco_mode", access::STATE_SET, "ON", "OFF").with_description("ECO mode (energy saving mode)"),
        e::enum_("sensor", access::STATE_SET, ["IN", "AL", "OU"]).with_description("Choose which sensor to use. Default: AL").with_category("config"),
        e::numeric("min_temperature", access::STATE_SET).with_unit("°C").with_description("Minimum temperature").with_value_min(0).with_value_max(20),
        e::numeric("max_temperature", access::STATE_SET).with_unit("°C").with_description("Maximum temperature").with_value_min(20).with_value_max(50),
        e::climate().with_local_temperature(access::STATE, "Current temperature measured on the device").with_setpoint("current_heating_setpoint", 0, 50, 1, access::STATE_SET).with_local_temperature_calibration(-9, 9, 1, access::STATE_SET).with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device").with_running_state(["idle", "heat"], access::STATE, "The current running state"),
        e::numeric("max_temperature_limit", access::STATE_SET).with_description("Max temperature limit").with_value_min(25).with_value_max(70).with_value_step(1),
        e::numeric("deadzone_temperature", access::STATE_SET).with_description("The difference between local temp and set temp that triggers heating").with_value_min(1).with_value_max(5).with_value_step(1).with_preset("default", 1, "Default value"),
        e::composite("programming_mode", "programming_mode", access::STATE_SET).with_description("Schedule: Weekdays, Saturday and Sunday. 4 slots each with hour(h), minute(m), temperature(t).").with_feature(e::numeric("0", access::STATE_SET).with_description("Weekdays (Monday-Friday), slot 1 - Hour").with_value_min(0).with_value_max(23)).with_feature(e::numeric("1", access::STATE_SET).with_description("Weekdays (Monday-Friday), slot 1 - Minute").with_value_min(0).with_value_max(59)).with_feature(e::numeric("3", access::STATE_SET).with_unit("°C").with_description("Weekdays (Monday-Friday), slot 1 - Temperature").with_value_min(5).with_value_max(45)).with_feature(e::numeric("4", access::STATE_SET).with_description("Weekdays (Monday-Friday), slot 2 - Hour").with_value_min(0).with_value_max(23)).with_feature(e::numeric("5", access::STATE_SET).with_description("Weekdays (Monday-Friday), slot 2 - Minute").with_value_min(0).with_value_max(59)).with_feature(e::numeric("7", access::STATE_SET).with_unit("°C").with_description("Weekdays (Monday-Friday), slot 2 - Temperature").with_value_min(5).with_value_max(45)).with_feature(e::numeric("8", access::STATE_SET).with_description("Weekdays (Monday-Friday), slot 3 - Hour").with_value_min(0).with_value_max(23)).with_feature(e::numeric("9", access::STATE_SET).with_description("Weekdays (Monday-Friday), slot 3 - Minute").with_value_min(0).with_value_max(59)).with_feature(e::numeric("11", access::STATE_SET).with_unit("°C").with_description("Weekdays (Monday-Friday), slot 3 - Temperature").with_value_min(5).with_value_max(45)).with_feature(e::numeric("12", access::STATE_SET).with_description("Weekdays (Monday-Friday), slot 4 - Hour").with_value_min(0).with_value_max(23)).with_feature(e::numeric("13", access::STATE_SET).with_description("Weekdays (Monday-Friday), slot 4 - Minute").with_value_min(0).with_value_max(59)).with_feature(e::numeric("15", access::STATE_SET).with_unit("°C").with_description("Weekdays (Monday-Friday), slot 4 - Temperature").with_value_min(5).with_value_max(45)).with_feature(e::numeric("16", access::STATE_SET).with_description("Saturday, slot 1 - Hour").with_value_min(0).with_value_max(23)).with_feature(e::numeric("17", access::STATE_SET).with_description("Saturday, slot 1 - Minute").with_value_min(0).with_value_max(59)).with_feature(e::numeric("19", access::STATE_SET).with_unit("°C").with_description("Saturday, slot 1 - Temperature").with_value_min(5).with_value_max(45)).with_feature(e::numeric("20", access::STATE_SET).with_description("Saturday, slot 2 - Hour").with_value_min(0).with_value_max(23)).with_feature(e::numeric("21", access::STATE_SET).with_description("Saturday, slot 2 - Minute").with_value_min(0).with_value_max(59)).with_feature(e::numeric("23", access::STATE_SET).with_unit("°C").with_description("Saturday, slot 2 - Temperature").with_value_min(5).with_value_max(45)).with_feature(e::numeric("24", access::STATE_SET).with_description("Saturday, slot 3 - Hour").with_value_min(0).with_value_max(23)).with_feature(e::numeric("25", access::STATE_SET).with_description("Saturday, slot 3 - Minute").with_value_min(0).with_value_max(59)).with_feature(e::numeric("27", access::STATE_SET).with_unit("°C").with_description("Saturday, slot 3 - Temperature").with_value_min(5).with_value_max(45)).with_feature(e::numeric("28", access::STATE_SET).with_description("Saturday, slot 4 - Hour").with_value_min(0).with_value_max(23)).with_feature(e::numeric("29", access::STATE_SET).with_description("Saturday, slot 4 - Minute").with_value_min(0).with_value_max(59)).with_feature(e::numeric("31", access::STATE_SET).with_unit("°C").with_description("Saturday, slot 4 - Temperature").with_value_min(5).with_value_max(45)).with_feature(e::numeric("32", access::STATE_SET).with_description("Sunday, slot 1 - Hour").with_value_min(0).with_value_max(23)).with_feature(e::numeric("33", access::STATE_SET).with_description("Sunday, slot 1 - Minute").with_value_min(0).with_value_max(59)).with_feature(e::numeric("35", access::STATE_SET).with_unit("°C").with_description("Sunday, slot 1 - Temperature").with_value_min(5).with_value_max(45)).with_feature(e::numeric("36", access::STATE_SET).with_description("Sunday, slot 2 - Hour").with_value_min(0).with_value_max(23)).with_feature(e::numeric("37", access::STATE_SET).with_description("Sunday, slot 2 - Minute").with_value_min(0).with_value_max(59)).with_feature(e::numeric("39", access::STATE_SET).with_unit("°C").with_description("Sunday, slot 2 - Temperature").with_value_min(5).with_value_max(45)).with_feature(e::numeric("40", access::STATE_SET).with_description("Sunday, slot 3 - Hour").with_value_min(0).with_value_max(23)).with_feature(e::numeric("41", access::STATE_SET).with_description("Sunday, slot 3 - Minute").with_value_min(0).with_value_max(59)).with_feature(e::numeric("43", access::STATE_SET).with_unit("°C").with_description("Sunday, slot 3 - Temperature").with_value_min(5).with_value_max(45)).with_feature(e::numeric("44", access::STATE_SET).with_description("Sunday, slot 4 - Hour").with_value_min(0).with_value_max(23)).with_feature(e::numeric("45", access::STATE_SET).with_description("Sunday, slot 4 - Minute").with_value_min(0).with_value_max(59)).with_feature(e::numeric("47", access::STATE_SET).with_unit("°C").with_description("Sunday, slot 4 - Temperature").with_value_min(5).with_value_max(45)),
    ],

    extend: [
        tuya::base(#{ time_start: "2000" }),
        tuya::datapoints([
            [1, "state", "onOff"],
            [1, "system_mode", #{ lookup: #{ "off": false, "heat": true } }],
            [2, "schedule_mode", #{ lookup: #{ "auto": tuya::enum_(0), "manual": tuya::enum_(1) } }],
            [16, "local_temperature", "divideBy10"],
            [18, "min_temperature", "raw"],
            [19, "local_temperature_calibration", "localTemperatureCalibration"],
            [32, "sensor", #{ lookup: #{ "IN": tuya::enum_(0), "AL": tuya::enum_(2), "OU": tuya::enum_(1) } }],
            [34, "max_temperature", "raw"],
            [39, "child_lock", "lockUnlock"],
            [40, "eco_mode", "onOff"],
            [47, "running_state", #{ lookup: #{ "idle": tuya::enum_(0), "heat": tuya::enum_(1) } }],
            [50, "current_heating_setpoint", "raw"],
            [68, "programming_mode", #{ from: "raw", to: |v, meta| {
                let merged = if type_of(meta.state.programming_mode) == "map" { meta.state.programming_mode } else { #{} };
                if type_of(v) == "map" { merged += v; }
                let out = [];
                for i in 0..48 {
                    let x = merged[`${i}`];
                    out.push(if x == () || x == 0 || x == false || x == "" { 0 } else { x });
                }
                out
            } }],
            [101, "max_temperature_limit", "raw"],
            [102, "deadzone_temperature", "raw"],
        ]),
    ],
});
