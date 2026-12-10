// Universal Electronics Inc UEHK2AZ0 — Xfinity security keypad
// Port of the zigbee-herdsman-converters definition (src/devices/universal_electronics_inc.ts, "UEHK2AZ0").

device(#{
    zigbee_model: ["H34450BA00-00007"],
    model: "UEHK2AZ0",
    vendor: "Universal Electronics Inc",
    description: "Xfinity security keypad",

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::contact(),
        e::temperature(),
        e::numeric("action_code", access::STATE).with_description("Pin code introduced."),
        e::numeric("action_transaction", access::STATE).with_description("Last action transaction number."),
        e::text("action_zone", access::STATE).with_description("Alarm zone. Default value 0"),
        e::action(["disarm", "arm_day_zones", "identify", "arm_night_zones", "arm_all_zones", "exit_delay", "emergency"]),
    ],

    from_zigbee: [fz::command_arm_with_transaction(), fz::temperature(), fz::battery(#{ voltage_to_percentage: "3V_2100" }), fz::ias_occupancy_alarm_1(), fz::identify(), fz::ias_contact_alarm_1(), fz::ias_ace_occupancy_with_timeout()],
    to_zigbee: [tz::arm_mode()],

    extend: [
        ias_get_panel_status_response(),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::bind("ssIasAce", #{ endpoint: 1 }),
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
