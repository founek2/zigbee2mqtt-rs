// Tuya TS0601_heat_meter — Ultrasonic heat meter
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_heat_meter").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_jt50ea5d" },
    ],
    model: "TS0601_heat_meter",
    vendor: "Tuya",
    description: "Ultrasonic heat meter",

    options: [
        e::numeric("cumulative_flow_precision", access::SET).with_description("Number of digits after decimal point for cumulative_flow, takes into effect on next report of device. This option can only decrease the precision, not increase it.").with_value_min(0).with_value_max(3),
        e::numeric("cumulative_flow_calibration", access::SET).with_description("Calibrates the cumulative_flow value (absolute offset), takes into effect on next report of device."),
        e::numeric("monthly_water_consumption_precision", access::SET).with_description("Number of digits after decimal point for monthly_water_consumption, takes into effect on next report of device. This option can only decrease the precision, not increase it.").with_value_min(0).with_value_max(3),
        e::numeric("monthly_water_consumption_calibration", access::SET).with_description("Calibrates the monthly_water_consumption value (absolute offset), takes into effect on next report of device."),
        e::numeric("daily_water_consumption_precision", access::SET).with_description("Number of digits after decimal point for daily_water_consumption, takes into effect on next report of device. This option can only decrease the precision, not increase it.").with_value_min(0).with_value_max(3),
        e::numeric("daily_water_consumption_calibration", access::SET).with_description("Calibrates the daily_water_consumption value (absolute offset), takes into effect on next report of device."),
        e::numeric("instantaneous_flow_rate_precision", access::SET).with_description("Number of digits after decimal point for instantaneous_flow_rate, takes into effect on next report of device. This option can only decrease the precision, not increase it.").with_value_min(0).with_value_max(3),
        e::numeric("instantaneous_flow_rate_calibration", access::SET).with_description("Calibrates the instantaneous_flow_rate value (absolute offset), takes into effect on next report of device."),
        e::numeric("cumulative_heat_precision", access::SET).with_description("Number of digits after decimal point for cumulative_heat, takes into effect on next report of device. This option can only decrease the precision, not increase it.").with_value_min(0).with_value_max(3),
        e::numeric("cumulative_heat_calibration", access::SET).with_description("Calibrates the cumulative_heat value (absolute offset), takes into effect on next report of device."),
        e::numeric("inlet_water_temperature_precision", access::SET).with_description("Number of digits after decimal point for inlet_water_temperature, takes into effect on next report of device. This option can only decrease the precision, not increase it.").with_value_min(0).with_value_max(3),
        e::numeric("inlet_water_temperature_calibration", access::SET).with_description("Calibrates the inlet_water_temperature value (absolute offset), takes into effect on next report of device."),
        e::numeric("outlet_water_temperature_precision", access::SET).with_description("Number of digits after decimal point for outlet_water_temperature, takes into effect on next report of device. This option can only decrease the precision, not increase it.").with_value_min(0).with_value_max(3),
        e::numeric("outlet_water_temperature_calibration", access::SET).with_description("Calibrates the outlet_water_temperature value (absolute offset), takes into effect on next report of device."),
        e::numeric("voltage_precision", access::SET).with_description("Number of digits after decimal point for voltage, takes into effect on next report of device. This option can only decrease the precision, not increase it.").with_value_min(0).with_value_max(3),
        e::numeric("voltage_calibration", access::SET).with_description("Calibrates the voltage value (absolute offset), takes into effect on next report of device."),
    ],

    exposes: [
        e::numeric("water_consumed", access::STATE).with_unit("m³").with_description("Total water consumption").with_value_min(0).with_value_step(0.001),
        e::numeric("monthly_water_consumption", access::STATE).with_unit("m³").with_description("Monthly water consumption").with_value_min(0).with_value_step(0.001),
        e::numeric("daily_water_consumption", access::STATE).with_unit("m³").with_description("Daily water consumption").with_value_min(0).with_value_step(0.001),
        e::enum_("report_period", access::STATE_SET, ["1h", "2h", "3h", "4h", "6h", "8h", "12h", "24h", "48h", "72h"]).with_description("Report period"),
        e::text("fault", access::STATE).with_description("Alarm event status"),
        e::binary("prepayment_switch", access::STATE_SET, "ON", "OFF").with_description("Cumulative metering switch"),
        e::numeric("cumulative_heat", access::STATE).with_unit("kWh").with_description("Cumulative heat").with_value_min(0).with_value_step(0.01),
        e::text("meter_id", access::STATE).with_description("Meter identification number"),
        e::numeric("instantaneous_flow_rate", access::STATE).with_unit("m³/h").with_description("Instantaneous flow rate").with_value_min(0).with_value_step(0.001),
        e::numeric("inlet_water_temperature", access::STATE).with_unit("°C").with_description("Inlet water temperature").with_value_min(0).with_value_step(0.01),
        e::numeric("outlet_water_temperature", access::STATE).with_unit("°C").with_description("Outlet water temperature").with_value_min(0).with_value_step(0.01),
        e::battery_voltage(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "water_consumed", "divideBy1000"],
            [2, "monthly_water_consumption", "waterConsumption"],
            [3, "daily_water_consumption", "waterConsumption"],
            [4, "report_period", #{ lookup: #{ "1h": tuya::enum_(0), "2h": tuya::enum_(1), "3h": tuya::enum_(2), "4h": tuya::enum_(3), "6h": tuya::enum_(4), "8h": tuya::enum_(5), "12h": tuya::enum_(6), "24h": tuya::enum_(7), "48h": tuya::enum_(8), "72h": tuya::enum_(9) } }],
            [5, "fault", #{ from: |v, meta| if v == 0 { "OK" } else {
                let names = ["battery_alarm", "magnetism_alarm", "cover_alarm", "credit_alarm",
                    "switch_gaps_alarm", "meter_body_alarm", "abnormal_water_alarm", "arrearage_alarm",
                    "overflow_alarm", "revflow_alarm", "over_pre_alarm", "empty_pip_alarm", "transduce_alarm"];
                let faults = "";
                for i in 0..13 {
                    if (v & (1 << i)) != 0 {
                        if faults != "" { faults += ", "; }
                        faults += names[i];
                    }
                }
                faults
            } }],
            [7, "prepayment_switch", "onOff"],
            [8, "cumulative_heat", "divideBy100"],
            [16, "meter_id", "raw"],
            [19, "instantaneous_flow_rate", #{ from: |v, meta| if v.len() >= 4 {
                ((v[0] << 24) | (v[1] << 16) | (v[2] << 8) | v[3]) / 1000.0
            } else { 0 } }],
            [21, "inlet_water_temperature", "divideBy100"],
            [22, "outlet_water_temperature", "divideBy100"],
            [24, "voltage", "multiplyBy10"],
        ]),
    ],
});
