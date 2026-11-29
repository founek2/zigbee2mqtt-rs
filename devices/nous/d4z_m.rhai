// Nous D4Z-M — Smart energy monitor for 3P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/nous.ts).

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_agjqiu4h" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_agjqiu4h" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_agjqiu4h" },
    ],
    model: "D4Z-M",
    vendor: "Nous",
    description: "Smart energy monitor for 3P+N system",
    extend: [
        tuya::base(),
        tuya::datapoints([
        [1, "energy", "divideBy100"],
        [23, "produced_energy", "divideBy100"],
        [6, (), #{ phase_variant2_with_phase: "a" }],
        [7, (), #{ phase_variant2_with_phase: "b" }],
        [8, (), #{ phase_variant2_with_phase: "c" }],
        [9, "faults", "circuitBreakerFaults1"],
        [17, "alarm_set_1", "threshold_7"],
        [18, "alarm_set_2", "threshold_8"],
        [29, "power", "raw"],
        [32, "ac_frequency", "divideBy100"],
        [50, "power_factor", "raw"],
        // [12, 'clear_energy', onOff]
        [101, "device_locating", "onOff"],
        [102, "update_frequency", #{ divide_by: 1 }],
        [108, "power_factor_a", "raw"],
        [53, "energy_a", "divideBy100"],
        [57, "energy_produced_a", "divideBy100"],
        [117, "power_factor_b", "raw"],
        [54, "energy_b", "divideBy100"],
        [58, "energy_produced_b", "divideBy100"],
        [126, "power_factor_c", "raw"],
        [55, "energy_c", "divideBy100"],
        [59, "energy_produced_c", "divideBy100"],
        ]),
    ],
    exposes: [
        e::numeric("voltage_a", access::STATE).with_unit("V").with_description("Measured electrical potential value (phase A)"),
        e::numeric("voltage_b", access::STATE).with_unit("V").with_description("Measured electrical potential value (phase B)"),
        e::numeric("voltage_c", access::STATE).with_unit("V").with_description("Measured electrical potential value (phase C)"),
        e::numeric("power_a", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase A)"),
        e::numeric("power_b", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase B)"),
        e::numeric("power_c", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase C)"),
        e::numeric("current_a", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase A)"),
        e::numeric("current_b", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase B)"),
        e::numeric("current_c", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase C)"),
        e::numeric("energy", access::STATE).with_unit("kWh").with_description("Total forward active energy"),
        e::numeric("produced_energy", access::STATE).with_unit("kWh").with_description("Total reverse active energy"),
        e::numeric("power_factor", access::STATE).with_unit("%").with_description("Total power factor"),
        e::numeric("power", access::STATE).with_unit("W").with_description("Total active power"),
        e::numeric("ac_frequency", access::STATE).with_label("AC frequency").with_unit("Hz").with_description("Measured electrical AC frequency"),
        e::binary("device_locating", access::SET, "ON", "OFF").with_description("Locate device"),
        e::numeric("energy_a", access::STATE).with_unit("kWh").with_description("Sum of consumed energy (phase A)"),
        e::numeric("energy_b", access::STATE).with_unit("kWh").with_description("Sum of consumed energy (phase B)"),
        e::numeric("energy_c", access::STATE).with_unit("kWh").with_description("Sum of consumed energy (phase C)"),
        e::numeric("energy_produced_a", access::STATE).with_unit("kWh").with_description("Sum of produced energy (phase A)"),
        e::numeric("energy_produced_b", access::STATE).with_unit("kWh").with_description("Sum of produced energy (phase B)"),
        e::numeric("energy_produced_c", access::STATE).with_unit("kWh").with_description("Sum of produced energy (phase C)"),
        e::numeric("power_factor_a", access::STATE).with_unit("%").with_description("Instantaneous measured power factor (phase A)"),
        e::numeric("power_factor_b", access::STATE).with_unit("%").with_description("Instantaneous measured power factor (phase B)"),
        e::numeric("power_factor_c", access::STATE).with_unit("%").with_description("Instantaneous measured power factor (phase C)"),
        e::composite("alarm_set_1", "alarm_set_1", access::STATE_SET).with_description("Configuration for RS485 wired communication (if supported by device) and high power alarm").with_category("config")
            .with_feature(e::binary("rs485_baud_rate_enabled", access::STATE_SET, "ON", "OFF").with_label("RS485 baud rate"))
            .with_feature(e::enum_("rs485_baud_rate", access::STATE_SET, [2400, 4800, 9600, 19200, 38400]).with_label("RS485 baud rate"))
            .with_feature(e::binary("rs485_address_enabled", access::STATE_SET, "ON", "OFF").with_label("RS485 address"))
            .with_feature(e::numeric("rs485_address", access::STATE_SET).with_label("RS485 address").with_value_min(1).with_value_max(100).with_value_step(1))
            .with_feature(e::binary("rs485_data_format_enabled", access::STATE_SET, "ON", "OFF").with_label("RS485 data format"))
            .with_feature(e::enum_("rs485_data_format", access::STATE_SET, ["N81", "E81", "O81", "N82"]).with_label("RS485 data format"))
            .with_feature(e::binary("high_power_alarm", access::STATE_SET, "ON", "OFF").with_description("Trigger alarm when power draw exceeds the limit (Default OFF)"))
            .with_feature(e::numeric("high_power_threshold", access::STATE_SET).with_unit("kW").with_value_min(0).with_value_max(65535).with_value_step(1).with_description("Power limit (Default 25 kW)")),
        e::composite("alarm_set_2", "alarm_set_2", access::STATE_SET).with_description("Configuration for alarms and reporting frequency").with_category("config")
            .with_feature(e::binary("over_current_alarm", access::STATE_SET, "ON", "OFF").with_description("Trigger alarm when current is higher than the limit (Default OFF)"))
            .with_feature(e::numeric("over_current_threshold", access::STATE_SET).with_unit("A").with_value_min(0).with_value_max(65535).with_value_step(1).with_description("Current upper limit (Default 100A)"))
            .with_feature(e::binary("over_voltage_alarm", access::STATE_SET, "ON", "OFF").with_description("Trigger alarm when the voltage is above the limit (Default ON)"))
            .with_feature(e::numeric("over_voltage_threshold", access::STATE_SET).with_unit("V").with_value_min(0).with_value_max(65535).with_value_step(1).with_description("Voltage upper limit (Default 253V)"))
            .with_feature(e::binary("under_voltage_alarm", access::STATE_SET, "ON", "OFF").with_description("Trigger alarm when the voltage is below the limit (Default OFF)"))
            .with_feature(e::numeric("under_voltage_threshold", access::STATE_SET).with_unit("V").with_value_min(0).with_value_max(65535).with_value_step(1).with_description("Voltage lower limit (Default 180V)"))
            .with_feature(e::binary("unbalanced_load_alarm", access::STATE_SET, "ON", "OFF").with_description("Trigger alarm when power factor is below the limit (Default 15%)"))
            .with_feature(e::numeric("unbalanced_load_threshold", access::STATE_SET).with_unit("%").with_value_min(0).with_value_max(100).with_value_step(1).with_description("Power factor lower limit (Default 15%)"))
            .with_feature(e::binary("phase_loss_alarm", access::STATE_SET, "ON", "OFF").with_description("Trigger alarm when one phase is unavailable (Default OFF)"))
            .with_feature(e::binary("negative_active_power_alarm", access::STATE_SET, "ON", "OFF").with_description("Trigger alarm when the active power is negative (Default ON)"))
            .with_feature(e::binary("custom_data_reporting_interval", access::STATE_SET, "ON", "OFF"))
            .with_feature(e::numeric("data_reporting_interval", access::STATE_SET).with_unit("s").with_value_min(5).with_value_max(600).with_value_step(0.5).with_description("How often the device should report measurements (Default 5s)")),
        e::numeric("update_frequency", access::STATE_SET).with_unit("s").with_value_min(5).with_value_max(3600).with_preset("default", 30, "Default value").with_description("Update frequency"),
    ],
});
