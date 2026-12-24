// Aqara CTP-R01 — Cube T1 Pro
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "CTP-R01").
// The soft switch of the operation mode is native: `lumi::tz_cube_operation_mode()` keeps the
// mode and `lumi::fz_specific()` writes it when the cube next reports. Unlike herdsman, which
// publishes the new mode with that report, it comes in a message of its own after the write.

const OPTIONS = #{ manufacturer_code: 0x115f, disable_default_response: true, disable_response: true };

device(#{
    zigbee_model: ["lumi.remote.cagl02"],
    model: "CTP-R01",
    vendor: "Aqara",
    description: "Cube T1 Pro",
    white_label: [#{ vendor: "Aqara", model: "MFCZQ12LM" }],
    ota: true,

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::power_outage_count(false),
        e::enum_("operation_mode", access::SET, ["action_mode", "scene_mode"]).with_description(
            "[Soft Switch]: There is a configuration window, opens once an hour on itself, " +
            "only during which the cube will respond to mode switch. " +
            "Mode switch will be scheduled to take effect when the window becomes available. " +
            "You can also give it a throw action (no backward motion) to force a respond! " +
            "Otherwise, you may open lid and click LINK once to make the cube respond immediately. " +
            "[Hard Switch]: Open lid and click LINK button 5 times."),
        e::cube_side("side"),
        e::action(["shake", "throw", "tap", "slide", "flip180", "flip90", "hold", "side_up", "rotate_left", "rotate_right", "1_min_inactivity", "flip_to_side"]).with_description("Triggered action"),
        e::cube_side("action_from_side"),
        e::angle("action_angle"),
    ],

    from_zigbee: [
        lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
        lumi::action_multistate(),
        lumi::fz_action_analog(),
        // fz.ignore_onoff_report
        #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"], convert: |msg, meta| () },
    ],
    to_zigbee: [lumi::tz_cube_operation_mode()],

    configure: [
        zcl::computed(|meta| {
            let app = meta.device.app_version;
            [zcl::set_sw_build_id(`0.0.0_00${js_text(app)}`)]
        }),
        zcl::write("manuSpecificLumi", [["mode", 1]], OPTIONS + #{ endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x148], OPTIONS + #{ endpoint: 1 }),
    ],

    extend: [lumi::manu_specific_cluster(), quirk_checkin_interval("1_HOUR"), lumi::zigbee_ota()],
});
