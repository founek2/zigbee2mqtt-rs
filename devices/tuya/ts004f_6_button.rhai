// Tuya TS004F_6_button — Wireless switch with 6 buttons
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS004F_6_button").

device(#{
    fingerprint: [
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_r0o2dahu" },
    ],
    model: "TS004F_6_button",
    vendor: "Tuya",
    description: "Wireless switch with 6 buttons",

    exposes: [
        e::battery(),
        e::enum_("operation_mode", access::ALL, ["command", "event"]).with_description("Operation mode: \"command\" - for group control, \"event\" - for clicks"),
        e::action(["on", "off", "brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down", "1_single", "1_double", "1_hold", "2_single", "2_double", "2_hold", "3_single", "3_double", "3_hold", "4_single", "4_double", "4_hold", "5_single", "5_double", "5_hold", "6_single", "6_double", "6_hold"]),
    ],

    from_zigbee: [fz::battery(), tuya::fz_on_off_action(), tuya::fz_operation_mode(), fz::command_on(), fz::command_off(), fz::command_step(), fz::command_move()],
    to_zigbee: [tuya::tz_operation_mode()],

    extend: [
        tuya::base(),
    ],

    configure: [
        zcl::read("genBasic", [0x0004, 0x000, 0x0001, 0x0005, 0x0007, 0xfffe], #{ endpoint: 1 }),
        zcl::write("genOnOff", "tuyaOperationMode", "enum8", 1, #{ endpoint: 1 }),
        zcl::read("genOnOff", ["tuyaOperationMode"], #{ endpoint: 1 }),
        zcl::optional(zcl::read("manuSpecificTuya3", [0xd011], #{ endpoint: 1 })),
        zcl::read("genPowerCfg", ["batteryVoltage", "batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::for_endpoints([1], [zcl::bind("genOnOff", #{ endpoint: 1 })]),
        zcl::for_endpoints([2], [zcl::bind("genOnOff", #{ endpoint: 2 })]),
        zcl::for_endpoints([3], [zcl::bind("genOnOff", #{ endpoint: 3 })]),
        zcl::for_endpoints([4], [zcl::bind("genOnOff", #{ endpoint: 4 })]),
        zcl::for_endpoints([5], [zcl::bind("genOnOff", #{ endpoint: 5 })]),
        zcl::for_endpoints([6], [zcl::bind("genOnOff", #{ endpoint: 6 })]),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
