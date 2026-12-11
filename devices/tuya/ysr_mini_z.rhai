// Tuya YSR-MINI-Z — 2 in 1 dimming remote control and scene control
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "YSR-MINI-Z").

device(#{
    fingerprint: [
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_g9g2xnch" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_pcqjmcud" },
    ],
    model: "YSR-MINI-Z",
    vendor: "Tuya",
    description: "2 in 1 dimming remote control and scene control",

    exposes: [
        e::battery(),
        e::action(["on", "off", "brightness_move_up", "brightness_step_up", "brightness_step_down", "brightness_move_down", "brightness_stop", "color_temperature_step_down", "color_temperature_step_up", "1_single", "1_double", "1_hold", "2_single", "2_double", "2_hold", "3_single", "3_double", "3_hold", "4_single", "4_double", "4_hold"]),
        e::enum_("operation_mode", access::ALL, ["command", "event"]).with_description("Operation mode: \"command\" - for group control, \"event\" - for clicks"),
    ],

    from_zigbee: [fz::battery(), fz::command_on(), fz::command_off(), fz::command_step(), fz::command_move(), fz::command_stop(), fz::command_step_color_temperature(), tuya::fz_on_off_action(), tuya::fz_operation_mode()],
    to_zigbee: [tuya::tz_operation_mode()],

    extend: [
        tuya::base(#{ force_time_updates: true }),
    ],

    configure: [
        zcl::write("genOnOff", "tuyaOperationMode", "enum8", 1, #{ endpoint: 1 }),
        zcl::read("genOnOff", ["tuyaOperationMode"], #{ endpoint: 1 }),
        zcl::optional(zcl::read("manuSpecificTuya3", [0xd011], #{ endpoint: 1 })),
        zcl::read("genPowerCfg", ["batteryVoltage", "batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
