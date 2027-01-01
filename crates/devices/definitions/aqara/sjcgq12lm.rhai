// Aqara SJCGQ12LM — Water leak sensor T1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.flood.agl02"):
// lumi_basic, fz.ias_water_leak_alarm_1, lumi_specific; configure checks the IAS enrollment
// (`ensureLumiIasEnrollment`).

device(#{
    zigbee_model: ["lumi.flood.agl02"],
    model: "SJCGQ12LM",
    vendor: "Aqara",
    description: "Water leak sensor T1",
    version: "0.0.1",
    white_label: [
        #{ vendor: "Aqara", model: "WL-S02D" },
        #{ vendor: "Yandex", model: "YNDX-00521" },
    ],
    ota: true,

    exposes: [e::battery(), e::water_leak(), e::battery_low(), e::tamper(), e::battery_voltage()],

    from_zigbee: [
        lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
        fz::ias_water_leak_alarm_1(),
        lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
    ],

    configure: [zcl::ensure_ias_enrollment(1)],

    extend: [lumi::manu_specific_cluster(), quirk_checkin_interval("1_HOUR"), lumi::zigbee_ota()],
});
