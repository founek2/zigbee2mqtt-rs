// Tuya TS004F — Wireless switch with 4 buttons
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS004F").

device(#{
    fingerprint: [
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_nuombroo" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_xabckq1v" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_czuyt8lz" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_0ht8dnxj" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_b3mgfu0d" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_11pg3ima" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_et7afzxz" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_pftj0i7z" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_xffhmvhv" },
    ],
    model: "TS004F",
    vendor: "Tuya",
    description: "Wireless switch with 4 buttons",
    white_label: [
        #{ vendor: "Zemismart", model: "ZMR4", description: "Wireless switch with 4 buttons", fingerprint: [#{ manufacturer_name: "_TZ3000_11pg3ima" }, #{ manufacturer_name: "_TZ3000_et7afzxz" }] },
        #{ vendor: "Moes", model: "TS004F_1", description: "Wireless switch with 4 buttons", fingerprint: [#{ manufacturer_name: "_TZ3000_xabckq1v" }] },
        #{ vendor: "Nobø", model: "SWS-IZ", description: "Mode switch (Home/Sleep/Away/Vacation)", fingerprint: [#{ manufacturer_name: "_TZ3000_xffhmvhv" }] },
    ],

    exposes: [
        e::enum_("operation_mode", access::ALL, ["command", "event"]).with_description("Operation mode: \"command\" - for group control, \"event\" - for clicks"),
        e::action(["on", "off", "brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down", "color_temperature_step_up", "color_temperature_step_down", "brightness_stop", "1_single", "1_double", "1_hold", "2_single", "2_double", "2_hold", "3_single", "3_double", "3_hold", "4_single", "4_double", "4_hold"]),
    ],

    from_zigbee: [tuya::fz_on_off_action(), tuya::fz_operation_mode(), fz::command_on(), fz::command_off(), fz::command_step(), fz::command_move(), fz::command_stop(), fz::command_step_color_temperature()],
    to_zigbee: [tuya::tz_operation_mode()],

    extend: [
        tuya::base(),
        battery(#{ voltage: true }),
        identify(#{ is_sleepy: true }),
    ],

    configure: [
        zcl::read("genBasic", [0x0004, 0x000, 0x0001, 0x0005, 0x0007, 0xfffe], #{ endpoint: 1 }),
        zcl::write("genOnOff", "tuyaOperationMode", "enum8", 1, #{ endpoint: 1 }),
        zcl::read("genOnOff", ["tuyaOperationMode"], #{ endpoint: 1 }),
        zcl::optional(zcl::read("manuSpecificTuya3", [0xd011], #{ endpoint: 1 })),
        zcl::for_endpoints([1], [zcl::bind("genOnOff", #{ endpoint: 1 })]),
        zcl::for_endpoints([2], [zcl::bind("genOnOff", #{ endpoint: 2 })]),
        zcl::for_endpoints([3], [zcl::bind("genOnOff", #{ endpoint: 3 })]),
        zcl::for_endpoints([4], [zcl::bind("genOnOff", #{ endpoint: 4 })]),
    ],
});
