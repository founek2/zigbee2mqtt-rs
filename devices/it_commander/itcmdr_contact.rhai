// IT Commander ITCMDR_Contact — Contact Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ITCommander.ts, "ITCMDR_Contact").

device(#{
    zigbee_model: ["ITCMDR_Contact"],
    model: "ITCMDR_Contact",
    vendor: "IT Commander",
    description: "Contact Sensor",

    exposes: [
        e::contact(),
        e::battery(),
        e::voltage(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 2 }),
        zcl::bind("ssIasZone", #{ endpoint: 2 }),
        zcl::bind("genPowerCfg", #{ endpoint: 3 }),
        zcl::bind("ssIasZone", #{ endpoint: 3 }),
    ],
});
