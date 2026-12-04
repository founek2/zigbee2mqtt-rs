// Aqara MCCGQ13LM — Door and window sensor P1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.magnet.ac01").
// `lumiP1Battery`'s `meta.battery` (2850–3000 mV) is given to `lumi::fz_specific`. Its
// `deviceOptionsChanged` warning about an invalid `battery_voltage_range` isn't logged.

device(#{
    zigbee_model: ["lumi.magnet.ac01"],
    model: "MCCGQ13LM",
    vendor: "Aqara",
    description: "Door and window sensor P1",

    from_zigbee: [
        lumi::fz_contact(),
        fz::ias_contact_alarm_1(),
        lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
    ],
    exposes: [e::contact(), e::tamper()],

    extend: [
        lumi::manu_specific_cluster(),
        quirk_checkin_interval("1_HOUR"),
        lumi::p1_battery(),
        lumi::p1_detection_distance(),
        lumi::p1_action(),
    ],
});
