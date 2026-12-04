// Aqara JT-BZ-01AQ/A — Smart natural gas detector
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_gas.acn02").

fn lumi_read(id) {
    zcl::read("manuSpecificLumi", [id], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 })
}

device(#{
    zigbee_model: ["lumi.sensor_gas.acn02"],
    model: "JT-BZ-01AQ/A",
    vendor: "Aqara",
    description: "Smart natural gas detector",
    white_label: [#{ vendor: "Aqara", model: "JT-BZ-03AQ/A" }],
    ota: true,

    from_zigbee: [lumi::fz_specific()],
    to_zigbee: [
        lumi::tz_detector("alarm"),
        lumi::tz_detector("density"),
        lumi::tz_detector("gas_sensitivity"),
        lumi::tz_selftest(),
        lumi::tz_detector("buzzer"),
        lumi::tz_detector("buzzer_manual"),
        lumi::tz_detector("linkage_alarm"),
        lumi::tz_detector("state"),
        lumi::tz_detector("power_outage_count"),
    ],
    exposes: [
        e::gas().with_access(access::STATE_GET),
        e::numeric("gas_density", access::STATE_GET).with_unit("%LEL").with_description("Value of gas concentration"),
        e::enum_("gas_sensitivity", access::ALL, ["10%LEL", "15%LEL"])
            .with_description("Gas concentration value at which an alarm is triggered (\"10%LEL\" is more sensitive than \"15%LEL\")"),
        e::enum_("selftest", access::SET, ["selftest"])
            .with_description("Starts the self-test process (checking the indicator light and buzzer work properly)"),
        e::binary("test", access::STATE, true, false).with_description("Self-test in progress"),
        e::enum_("buzzer", access::SET, ["mute", "alarm"])
            .with_description("The buzzer can be muted and alarmed manually. During a gas alarm, the buzzer can be manually muted for 10 minutes (\"mute\"), but cannot be unmuted manually before this timeout expires. The buzzer cannot be pre-muted, as this function only works during a gas alarm. During the absence of a gas alarm, the buzzer can be manually alarmed (\"alarm\") and disalarmed (\"mute\"), but for this \"linkage_alarm\" option must be enabled"),
        e::binary("buzzer_manual_alarm", access::STATE_GET, true, false).with_description("Buzzer alarmed (manually)"),
        e::binary("buzzer_manual_mute", access::STATE_GET, true, false).with_description("Buzzer muted (manually)"),
        e::binary("linkage_alarm", access::ALL, true, false)
            .with_description("When this option is enabled and a gas alarm has occurred, then \"linkage_alarm_state\"=true, and when the gas alarm has ended or the buzzer has been manually muted, then \"linkage_alarm_state\"=false"),
        e::binary("linkage_alarm_state", access::STATE, true, false).with_description("\"linkage_alarm\" is triggered"),
        e::binary("state", access::STATE_GET, "preparation", "work")
            .with_description("\"Preparation\" or \"work\" (measurement of the gas concentration value and triggering of an alarm are only performed in the \"work\" state)"),
        e::power_outage_count().with_access(access::STATE_GET),
    ],

    configure: [
        zcl::write("manuSpecificLumi", 331, "uint8", 1, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE }),
        lumi_read(0x013a),
        lumi_read(0x013b),
        lumi_read(0x013d),
        lumi_read(0x0126),
        lumi_read(0x0139),
        lumi_read(0x010c),
        lumi_read(0x014b),
        lumi_read(0x0002),
    ],

    extend: [lumi::manu_specific_cluster(), lumi::zigbee_ota()],
});
