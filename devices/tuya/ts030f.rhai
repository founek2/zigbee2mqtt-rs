// Tuya TS030F — Smart blind controller
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS030F").

device(#{
    zigbee_model: ["TS030F"],
    model: "TS030F",
    vendor: "Tuya",
    description: "Smart blind controller",
    white_label: [
        #{ vendor: "Lidl", model: "HG09648", description: "Livarno roller blinds", fingerprint: [#{ manufacturer_name: "_TZB000_42ha4rsc" }] },
    ],

    exposes: [
        e::cover().with_position(),
        e::enum_("border", access::SET, ["up", "down", "up_delete", "down_delete"]),
        e::numeric("calibration_time", access::ALL).with_value_min(0).with_value_max(100),
        e::binary("motor_reversal", access::ALL, "ON", "OFF").with_description("Reverse the motor, resets all endpoints! Also the upper border after hardware initialisation. Be careful!After this you have to turn off and turn on the roller so that it can drive into the uppest position."),
    ],

    from_zigbee: [fz::cover_position_tilt(), tuya::fz_cover_options_2()],
    to_zigbee: [tz::cover_position_tilt(), tz::cover_state(), #{ key: ["border"],
           convert_set: |key, value, meta| {
               let border = get_from_lookup(value, [["up", 0], ["down", 1], ["up_delete", 2], ["down_delete", 3]]);
               [zcl::write("57345", 57345, "enum8", border)]
           } }, tuya::tz_moes_cover_calibration(), tuya::tz_cover_reversal()],

    extend: [
        tuya::base(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, #{ endpoint: 1 }),
    ],
});
