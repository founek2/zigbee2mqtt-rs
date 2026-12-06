// EVOLOGY PSE03-V1.1.0 — Sound and flash siren
// Port of the zigbee-herdsman-converters definition (src/devices/evology.ts, "PSE03-V1.1.0").

device(#{
    zigbee_model: ["PSE03-V1.1.0"],
    model: "PSE03-V1.1.0",
    vendor: "EVOLOGY",
    description: "Sound and flash siren",
    disable_default_response: true,

    extend: [
        ias_zone_alarm(#{ zone_type: "alarm", zone_attributes: ["alarm_1", "tamper"] }),
        ias_warning(#{ max_duration: true }),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::read("ssIasZone", ["zoneState", "iasCieAddr", "zoneId", "zoneStatus"], #{ endpoint: 1 }),
        zcl::read("ssIasWd", ["maxDuration"], #{ endpoint: 1 }),
    ],
});
