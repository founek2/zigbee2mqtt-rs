// LivingWise LVS-SM10ZW — Door or window contact switch
// Port of the zigbee-herdsman-converters definition (src/devices/livingwise.ts, "LVS-SM10ZW").

device(#{
    zigbee_model: ["e70f96b3773a4c9283c6862dbafb6a99"],
    model: "LVS-SM10ZW",
    vendor: "LivingWise",
    description: "Door or window contact switch",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1()],
});
