// Centralite 3400-D — 3-Series security keypad
// Port of the zigbee-herdsman-converters definition (src/devices/centralite.ts, "3400-D").

device(#{
    zigbee_model: ["3400-D", "3400"],
    model: "3400-D",
    vendor: "Centralite",
    description: "3-Series security keypad",

    exposes: [
        e::battery(),
        e::temperature(),
        e::occupancy(),
        e::numeric("action_code", access::STATE).with_description("Pin code introduced."),
        e::numeric("action_transaction", access::STATE).with_description("Last action transaction number."),
        e::text("action_zone", access::STATE).with_description("Alarm zone. Default value 0"),
        e::action(["disarm", "arm_day_zones", "arm_night_zones", "arm_all_zones", "exit_delay", "emergency"]),
    ],

    from_zigbee: [fz::command_arm_with_transaction(), fz::temperature(), fz::battery(#{ voltage_to_percentage: "3V_2100" }), fz::ias_ace_occupancy_with_timeout()],
    to_zigbee: [tz::arm_mode()],

    extend: [
        ias_get_panel_status_response(),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::bind("ssIasAce", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
