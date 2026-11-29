// Nous D5Z — Zigbee smart energy meter with leakage and prepayment
// Port of the zigbee-herdsman-converters definition (src/devices/nous.ts).

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_t9ffmdin" },
    ],
    model: "D5Z",
    vendor: "Nous",
    description: "Zigbee smart energy meter with leakage and prepayment",
    extend: [
        tuya::base(#{ query_on_configure: true }),
        tuya::datapoints([
        [1, "energy", "divideBy100"],  // total_forward_energy
        [6, (), "phaseVariant4"],  // phase_a
        [9, "faults", "circuitBreakerFaults"],
        [11, "prepayment", "onOff"],  // switch_prepayment
        [12, "energy_balance_reset", "reset"],  // clear_energy
        [13, "energy_balance", "divideBy100"],  // balance_energy
        [14, "energy_balance_add", "energyBalanceAdd"],  // charge_energy
        [15, "leakage_current", "raw"],
        [16, "state", "onOffWithZeros"],
        [17, "alarm_set_1", "threshold_4"],
        [18, "alarm_set_2", "threshold_5"],
        [101, (), ()],  // something deprecated
        [102, "reclosing_count", "raw"],  // reclosing_allowed_times
        [103, "device_temperature", "raw"],  // temp_current
        [104, "reclosing", "onOff"],  // reclosing_enable
        [105, "countdown", "raw"],  // timer
        [106, "cycle_schedule", "cycleSchedule"],  // device responds, but it's not effective, even in tuya app??
        [107, "reclosing_delay", "raw"],  // reclose_recover_seconds
        [108, "random_timing", "raw"],  // unused in tuya app
        [109, "inching", "inchingSwitch2"],  // switch_inching
        [110, "energy_produced", "divideBy100"],  // reverse_energy_total
        [119, "power_on_delay", "raw"],  // device not responding, even in tuya app
        [124, "over_current_threshold_time", "raw"],  // overcurrent_event_threshold_time
        [125, "lost_flow_threshold_time", "raw"],  // unknown
        [126, "alarm_set_3", "threshold_6"],
        [127, "status", "circuitBreakerStatus"],
        [134, "power_on_behavior", "powerOnBehaviorEnum"],  // relay_status_for_power_on
        ]),
    ],
    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_description("On/off state of the circuit (WARNING: It may automatically switch ON after a fault is cleared. See Reclosing option)"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_value_min(0).with_value_max(86400).with_value_step(1).with_description("Toggle the device after a set duration (one time action)"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_description("State to apply after a power outage (It takes ~35s to check faults before applying)").with_category("config"),
        e::composite("inching", "inching", access::STATE_SET).with_description("Inching configuration").with_category("config")
            .with_feature(e::binary("state", access::STATE_SET, "ON", "OFF").with_description("Whenever the device is switched ON, switch it OFF automatically after the configured delay"))
            .with_feature(e::numeric("minutes", access::STATE_SET).with_unit("m").with_value_min(0).with_value_max(1440).with_description("Minutes component of the delay duration"))
            .with_feature(e::numeric("seconds", access::STATE_SET).with_unit("s").with_value_min(0).with_value_max(59).with_description("Seconds component of the delay duration")),
        e::enum_("status", access::STATE, ["off", "consumption", "production"]).with_description("Current operating status").with_category("diagnostic"),
        e::numeric("power", access::STATE).with_unit("W").with_description("Instantaneous measured power"),
        e::numeric("current", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current"),
        e::numeric("voltage", access::STATE).with_unit("V").with_description("Measured electrical potential value"),
        e::numeric("energy", access::STATE).with_unit("kWh").with_description("Sum of consumed energy"),
        e::numeric("energy_produced", access::STATE).with_unit("kWh").with_description("Sum of produced energy"),
        e::numeric("leakage_current", access::STATE).with_unit("mA").with_description("Current measured by the external ring. Place it over BOTH live and neutral wires to detect leakage current").with_category("diagnostic"),
        e::numeric("device_temperature", access::STATE).with_unit("°C").with_description("Temperature of the device").with_category("diagnostic"),
        e::list("faults", access::STATE, e::enum_("fault", access::STATE, ["short_circuit", "surge", "overload", "leakage_current", "temperature", "fire", "high_power", "self_test", "over_current", "unbalance", "over_voltage", "under_voltage", "miss_phase", "outage", "magnetism", "credit", "no_balance"])).with_description("List of current faults").with_category("diagnostic"),
        e::binary("reclosing", access::STATE_SET, "ON", "OFF").with_description("Automatically attempt switching ON the circuit after it was turned OFF by a detected fault (WARNING: It seems this happens even when disabled)").with_category("config"),
        e::numeric("reclosing_delay", access::STATE_SET).with_unit("s").with_value_min(1).with_value_max(99).with_value_step(1).with_description("Time to wait after the fault is cleared, before attempting reclose").with_category("config"),
        e::numeric("reclosing_count", access::STATE_SET).with_value_min(0).with_value_max(30).with_value_step(1).with_description("Number of allowed reclosing attempts per fault").with_category("config"),
        e::binary("prepayment", access::STATE_SET, "ON", "OFF").with_description("Automatically switch OFF the circuit when the energy balance reaches zero").with_category("config"),
        e::numeric("energy_balance", access::STATE).with_unit("kWh").with_description("Amount of energy allowed for consumption (Decreases when Prepayment is enabled)").with_category("diagnostic"),
        e::numeric("energy_balance_add", access::STATE_SET).with_unit("kWh").with_value_min(0).with_value_max(999999).with_value_step(0.01).with_description("Add an amount of energy to the balance").with_category("config"),
        e::enum_("energy_balance_reset", access::STATE_SET, ["RESET"]).with_description("Set the energy balance to zero").with_category("config"),
        e::composite("alarm_set_1", "alarm_set_1", access::STATE_SET).with_description("Leakage current and temperature alarms configuration").with_category("config")
            .with_feature(e::binary("leakage_current_alarm", access::STATE_SET, "ON", "OFF").with_description("Automatically switch OFF the circuit when the leakage current is above the limit (Default ON)"))
            .with_feature(e::numeric("leakage_current_threshold", access::STATE_SET).with_unit("mA").with_value_min(1).with_value_max(99).with_value_step(1).with_description("Leakage current limit (Default 50mA)"))
            .with_feature(e::binary("device_temperature_alarm", access::STATE_SET, "ON", "OFF").with_description("Automatically switch OFF the circuit when the measured temperature exceeds the limit (Default ON)"))
            .with_feature(e::numeric("device_temperature_threshold", access::STATE_SET).with_unit("°C").with_value_min(10).with_value_max(85).with_value_step(1).with_description("Temperature limit (Default 80°C)")),
        e::numeric("over_current_threshold_time", access::STATE_SET).with_unit("s").with_value_min(0).with_value_max(999).with_value_step(1).with_description("Time overcurrent is allowed before the circuit is switched OFF (Default 0s)").with_category("config"),
        e::composite("alarm_set_2", "alarm_set_2", access::STATE_SET).with_description("Current and voltage alarms configuration").with_category("config")
            .with_feature(e::binary("over_current_alarm", access::STATE_SET, "ON", "OFF").with_description("Automatically switch OFF the circuit when the circuit draws more current than the limit (Default ON)"))
            .with_feature(e::numeric("over_current_threshold", access::STATE_SET).with_unit("A").with_value_min(1).with_value_max(80).with_value_step(0.1).with_description("Current upper limit (Default 63A)"))
            .with_feature(e::binary("over_voltage_alarm", access::STATE_SET, "ON", "OFF").with_description("Automatically switch OFF the circuit when the voltage is above the limit (Default ON)"))
            .with_feature(e::numeric("over_voltage_threshold", access::STATE_SET).with_unit("V").with_value_min(120).with_value_max(300).with_value_step(1).with_description("Voltage upper limit (Default 275V)"))
            .with_feature(e::binary("under_voltage_alarm", access::STATE_SET, "ON", "OFF").with_description("Automatically switch OFF the circuit when the voltage is below the limit (Default ON)"))
            .with_feature(e::numeric("under_voltage_threshold", access::STATE_SET).with_unit("V").with_value_min(80).with_value_max(210).with_value_step(1).with_description("Voltage lower limit (Default 175V)")),
        e::composite("alarm_set_3", "alarm_set_3", access::STATE_SET).with_description("Lost flow alarm configuration").with_category("config")
            .with_feature(e::binary("lost_flow_alarm", access::STATE_SET, "ON", "OFF").with_description("Unknown"))
            .with_feature(e::numeric("lost_flow_threshold", access::STATE_SET).with_unit("A").with_value_min(1).with_value_max(100).with_value_step(0.1).with_description("Unknown")),
        e::numeric("lost_flow_threshold_time", access::STATE_SET).with_unit("s").with_value_min(0).with_value_max(999).with_value_step(1).with_description("Unknown (Default 0s)").with_category("config"),
    ],
});
