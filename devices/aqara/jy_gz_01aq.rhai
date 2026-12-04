// Aqara JY-GZ-01AQ — Smart smoke detector
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_smoke.acn03").

fn lumi_read(id) {
    zcl::read("manuSpecificLumi", [id], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 })
}

device(#{
    zigbee_model: ["lumi.sensor_smoke.acn03"],
    model: "JY-GZ-01AQ",
    vendor: "Aqara",
    description: "Smart smoke detector",
    white_label: [#{ vendor: "Aqara", model: "JY-GZ-03AQ" }],
    ota: true,

    from_zigbee: [
        lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2475, max: 3000 } }),
        fz::battery(#{ voltage_to_percentage: #{ min: 2475, max: 3000 } }),
        fz::ias_smoke_alarm_1(),
    ],
    to_zigbee: [
        lumi::tz_detector("alarm"),
        lumi::tz_detector("density"),
        lumi::tz_selftest(),
        lumi::tz_detector("buzzer"),
        lumi::tz_detector("buzzer_manual"),
        lumi::tz_detector("heartbeat_indicator"),
        lumi::tz_detector("linkage_alarm"),
    ],
    exposes: [
        e::smoke().with_access(access::STATE_GET),
        e::numeric("smoke_density", access::STATE_GET).with_description("Value of smoke concentration"),
        e::numeric("smoke_density_dbm", access::STATE_GET).with_unit("dB/m").with_description("Value of smoke concentration in dB/m"),
        e::enum_("selftest", access::SET, ["selftest"])
            .with_description("Starts the self-test process (checking the indicator light and buzzer work properly)"),
        e::binary("test", access::STATE, true, false).with_description("Self-test in progress"),
        e::enum_("buzzer", access::SET, ["mute", "alarm"])
            .with_description("The buzzer can be muted and alarmed manually. During a smoke alarm, the buzzer can be manually muted for 80 seconds (\"mute\") and unmuted (\"alarm\"). The buzzer cannot be pre-muted, as this function only works during a smoke alarm. During the absence of a smoke alarm, the buzzer can be manually alarmed (\"alarm\") and disalarmed (\"mute\"), but for this \"linkage_alarm\" option must be enabled"),
        e::binary("buzzer_manual_alarm", access::STATE_GET, true, false).with_description("Buzzer alarmed (manually)"),
        e::binary("buzzer_manual_mute", access::STATE_GET, true, false).with_description("Buzzer muted (manually)"),
        e::binary("heartbeat_indicator", access::ALL, true, false)
            .with_description("When this option is enabled then in the normal monitoring state, the green indicator light flashes every 60 seconds"),
        e::binary("linkage_alarm", access::ALL, true, false)
            .with_description("When this option is enabled and a smoke alarm has occurred, then \"linkage_alarm_state\"=true, and when the smoke alarm has ended or the buzzer has been manually muted, then \"linkage_alarm_state\"=false"),
        e::binary("linkage_alarm_state", access::STATE, true, false).with_description("\"linkage_alarm\" is triggered"),
        e::battery(),
        e::battery_voltage(),
        e::power_outage_count(false),
    ],

    configure: [
        zcl::write("manuSpecificLumi", 331, "uint8", 1, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        lumi_read(0x013a),
        lumi_read(0x013b),
        lumi_read(0x013c),
        lumi_read(0x013d),
        lumi_read(0x0126),
        lumi_read(0x014b),
    ],

    extend: [lumi::manu_specific_cluster(), quirk_checkin_interval("1_HOUR"), lumi::zigbee_ota()],
});
