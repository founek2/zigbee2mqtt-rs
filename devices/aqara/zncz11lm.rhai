// Aqara ZNCZ11LM — Smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.plug.aq1").
// The plug asks the coordinator for the time; it is answered in local seconds since 2000
// (`customTimeResponse("2000_LOCAL")`).

device(#{
    zigbee_model: ["lumi.plug.aq1"],
    model: "ZNCZ11LM",
    vendor: "Aqara",
    description: "Smart plug",

    exposes: [
        e::switch_(),
        e::power().with_access(access::STATE_GET),
        e::energy(),
        e::device_temperature(),
        e::voltage(),
        e::power_outage_memory(),
        e::led_disabled_night(),
        e::auto_off(30),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_power(), lumi::fz_basic()],
    to_zigbee: [tz::on_off(), lumi::tz_power(), lumi::tz_led_disabled_night(), lumi::tz_switch_power_outage_memory(), lumi::tz_auto_off()],

    extend: [custom_time_response("2000_LOCAL")],
});
