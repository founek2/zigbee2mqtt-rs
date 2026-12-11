// Woox R7051 — Smart siren
// Port of the zigbee-herdsman-converters definition (src/devices/woox.ts, "R7051").

device(#{
    fingerprint: [
        #{ model_id: "TS0219", manufacturer_name: "_TYZB01_ynsiasng" },
        #{ model_id: "TS0219", manufacturer_name: "_TYZB01_bwsijaty" },
        #{ model_id: "TS0219", manufacturer_name: "_TYZB01_rs7ff6o7" },
    ],
    model: "R7051",
    vendor: "Woox",
    description: "Smart siren",
    disable_default_response: true,

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::composite("warning", "warning", access::SET).with_feature(e::enum_("mode", access::SET, ["stop", "burglar", "fire", "emergency", "police_panic", "fire_panic", "emergency_panic"]).with_description("Mode of the warning (sound effect)")).with_feature(e::enum_("level", access::SET, ["low", "medium", "high", "very_high"]).with_description("Sound level")).with_feature(e::enum_("strobe_level", access::SET, ["low", "medium", "high", "very_high"]).with_description("Intensity of the strobe")).with_feature(e::binary("strobe", access::SET, true, false).with_description("Turn on/off the strobe (light) during warning")).with_feature(e::numeric("strobe_duty_cycle", access::SET).with_description("Length of the flash cycle").with_value_min(0).with_value_max(10)).with_feature(e::numeric("duration", access::SET).with_unit("s").with_description("Duration in seconds of the alarm")),
        e::binary("alarm", access::STATE, true, false),
        e::binary("ac_connected", access::STATE, true, false).with_description("Is the device plugged in"),
        e::numeric("volume", access::ALL).with_description("Volume of siren").with_value_min(0).with_value_max(100),
        e::numeric("duration", access::ALL).with_description("Duration of siren").with_value_min(0).with_value_max(3600),
    ],

    from_zigbee: [fz::battery(), tuya::fz_ts0216_siren(), fz::ias_alarm_only_alarm_1(), fz::power_source()],
    to_zigbee: [tz::warning(), tuya::tz_ts0216_volume(), tuya::tz_ts0216_duration()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
