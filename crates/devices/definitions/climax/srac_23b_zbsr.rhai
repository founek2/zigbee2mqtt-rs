// Climax SRAC-23B-ZBSR — Smart siren
// Port of the zigbee-herdsman-converters definition (src/devices/climax.ts, "SRAC-23B-ZBSR").

device(#{
    zigbee_model: ["SRACBP5_00.00.03.06TC", "SRAC_00.00.00.16TC", "SRACBP5_00.00.05.10TC", "SRACB_00.00.03.07TC"],
    model: "SRAC-23B-ZBSR",
    vendor: "Climax",
    description: "Smart siren",

    extend: [
        battery(#{ low_status: true, percentage: false, percentage_reporting: false }),
        ias_zone_alarm(#{ zone_type: "alarm", zone_attributes: ["alarm_1", "tamper"] }),
        ias_warning(#{ max_duration: #{ "min": 0, "max": 600 } }),
        extend(#{
            exposes: [e::composite("squawk", "squawk", access::SET).with_feature(e::enum_("state", access::SET, ["system_is_armed", "system_is_disarmed"]).with_description("Set Squawk state")).with_feature(e::enum_("level", access::SET, ["low", "medium", "high", "very_high"]).with_description("Sound level")).with_feature(e::binary("strobe", access::SET, true, false).with_description("Turn on/off the strobe (light) for Squawk"))],
            to_zigbee: [tz::squawk()],
        }),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::read("ssIasZone", ["zoneState", "iasCieAddr", "zoneId"], #{ endpoint: 1 }),
        zcl::read("ssIasWd", ["maxDuration"], #{ endpoint: 1 }),
    ],
});
