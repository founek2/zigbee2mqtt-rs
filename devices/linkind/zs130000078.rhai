// Linkind ZS130000078 — Security keypad battery
// Port of the zigbee-herdsman-converters definition (src/devices/linkind.ts, "ZS130000078").

device(#{
    zigbee_model: ["ZB-KeypadGeneric-D0002"],
    model: "ZS130000078",
    vendor: "Linkind",
    description: "Security keypad battery",

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::battery_low(),
        e::occupancy(),
        e::tamper(),
        e::numeric("action_code", access::STATE).with_description("Pin code introduced."),
        e::numeric("action_transaction", access::STATE).with_description("Last action transaction number."),
        e::text("action_zone", access::STATE).with_description("Alarm zone. Default value 23"),
        e::action(["panic", "disarm", "arm_day_zones", "arm_all_zones", "exit_delay", "entry_delay"]),
    ],

    from_zigbee: [fz::command_arm_with_transaction(), fz::battery(#{ voltage_to_percentage: "3V_2100" }), fz::ias_ace_occupancy_with_timeout(), fz::ias_smoke_alarm_1(), fz::command_panic()],
    to_zigbee: [tz::arm_mode()],

    extend: [
        ias_get_panel_status_response(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::bind("ssIasAce", #{ endpoint: 1 }),
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
