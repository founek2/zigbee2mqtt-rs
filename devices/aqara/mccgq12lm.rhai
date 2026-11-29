// Aqara MCCGQ12LM — Door and window sensor T1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.magnet.agl02").

device(#{
    zigbee_model: ["lumi.magnet.agl02"],
    model: "MCCGQ12LM",
    vendor: "Aqara",
    description: "Door and window sensor T1",
    white_label: [
        #{ vendor: "Aqara", model: "DW-S03D" },
        #{ vendor: "Yandex", model: "YNDX-00520" },
    ],

    exposes: [e::contact(), e::battery(), e::battery_voltage()],

    from_zigbee: [lumi::fz_contact(), lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), fz::ias_contact_alarm_1()],

    extend: [quirk_checkin_interval("1_HOUR")],
});
