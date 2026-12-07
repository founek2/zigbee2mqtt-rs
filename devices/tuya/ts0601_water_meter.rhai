// Tuya TS0601_water_meter — Ultrasonic water meter
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_water_meter").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_ajlu4cud" },
    ],
    model: "TS0601_water_meter",
    vendor: "Tuya",
    description: "Ultrasonic water meter",

    options: [
        e::numeric("water_consumed_precision", access::SET).with_description("Number of digits after decimal point for water_consumed, takes into effect on next report of device. This option can only decrease the precision, not increase it.").with_value_min(0).with_value_max(3),
        e::numeric("water_consumed_calibration", access::SET).with_description("Calibrates the water_consumed value (absolute offset), takes into effect on next report of device."),
        e::numeric("month_consumption_precision", access::SET).with_description("Number of digits after decimal point for month_consumption, takes into effect on next report of device. This option can only decrease the precision, not increase it.").with_value_min(0).with_value_max(3),
        e::numeric("month_consumption_calibration", access::SET).with_description("Calibrates the month_consumption value (absolute offset), takes into effect on next report of device."),
        e::numeric("daily_consumption_precision", access::SET).with_description("Number of digits after decimal point for daily_consumption, takes into effect on next report of device. This option can only decrease the precision, not increase it.").with_value_min(0).with_value_max(3),
        e::numeric("daily_consumption_calibration", access::SET).with_description("Calibrates the daily_consumption value (absolute offset), takes into effect on next report of device."),
        e::numeric("flow_rate_precision", access::SET).with_description("Number of digits after decimal point for flow_rate, takes into effect on next report of device. This option can only decrease the precision, not increase it.").with_value_min(0).with_value_max(3),
        e::numeric("flow_rate_calibration", access::SET).with_description("Calibrates the flow_rate value (absolute offset), takes into effect on next report of device."),
        e::numeric("reverse_water_consumed_precision", access::SET).with_description("Number of digits after decimal point for reverse_water_consumed, takes into effect on next report of device. This option can only decrease the precision, not increase it.").with_value_min(0).with_value_max(3),
        e::numeric("reverse_water_consumed_calibration", access::SET).with_description("Calibrates the reverse_water_consumed value (absolute offset), takes into effect on next report of device."),
        e::numeric("temperature_precision", access::SET).with_description("Number of digits after decimal point for temperature, takes into effect on next report of device. This option can only decrease the precision, not increase it.").with_value_min(0).with_value_max(3),
        e::numeric("temperature_calibration", access::SET).with_description("Calibrates the temperature value (absolute offset), takes into effect on next report of device."),
    ],

    exposes: [
        e::numeric("water_consumed", access::STATE).with_unit("m³").with_description("Total water consumption").with_value_min(0).with_value_step(0.001),
        e::numeric("month_consumption", access::STATE).with_unit("m³").with_description("Monthly water consumption").with_value_min(0).with_value_step(0.001),
        e::numeric("daily_consumption", access::STATE).with_unit("m³").with_description("Daily water consumption").with_value_min(0).with_value_step(0.001),
        e::numeric("flow_rate", access::STATE).with_unit("m³/h").with_description("Instantaneous flow rate").with_value_min(0).with_value_step(0.001),
        e::numeric("reverse_water_consumed", access::STATE).with_unit("m³").with_description("Reverse water consumption").with_value_min(0).with_value_step(0.001),
        e::enum_("report_period", access::STATE_SET, ["1h", "2h", "3h", "4h", "6h", "8h", "12h", "24h"]).with_description("Report period"),
        e::text("meter_id", access::STATE).with_description("Meter identification number"),
        e::temperature(),
        e::battery_voltage(),
        e::text("faults", access::STATE).with_description("Active fault status"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "water_consumed", "divideBy1000"],
            [2, "month_consumption", #{ from: |v, meta| if v.len() >= 8 { v.read_uint32_be(v.len() - 4) / 1000.0 } else { () } }],
            [3, "daily_consumption", #{ from: |v, meta| if v.len() >= 8 { v.read_uint32_be(v.len() - 4) / 1000.0 } else { () } }],
            [21, "flow_rate", #{ from: |v, meta| if v.len() >= 4 { v.read_uint32_be(v.len() - 4) / 1000.0 } else { () } }],
            [4, "report_period", #{ lookup: #{ "1h": 0, "2h": 1, "3h": 2, "4h": 3, "6h": 4, "8h": 5, "12h": 6, "24h": 7 } }],
            [5, "faults", #{ from: |v, meta| {
                if v == 0 { return "no_alarm"; }
                let names = ["battery_alarm", "magnetism_alarm", "cover_alarm", "credit_alarm", "switch_gaps_alarm",
                    "meter_body_alarm", "abnormal_water_alarm", "arrearage_alarm", "overflow_alarm", "revflow_alarm",
                    "over_pre_alarm", "empty_pipe_alarm", "transducer_alarm"];
                let faults = "";
                for i in 0..names.len() {
                    if (v & (1 << i)) != 0 { faults += if faults == "" { names[i] } else { "," + names[i] }; }
                }
                faults
            } }],
            [16, "meter_id", "raw"],
            [18, "reverse_water_consumed", #{ from: |v, meta| if v.len() >= 4 { v.read_uint32_be(0) / 1000.0 } else { () } }],
            [22, "temperature", "divideBy100"],
            [26, "voltage", "multiplyBy10"],
        ]),
    ],
});
