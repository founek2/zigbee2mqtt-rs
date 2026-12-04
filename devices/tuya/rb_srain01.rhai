// Tuya RB-SRAIN01 — Solar rain sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "RB-SRAIN01").

device(#{
    fingerprint: [
        #{ model_id: "TS0207", manufacturer_name: "_TZ3210_tgvtvdoc" },
        #{ model_id: "TS0207", manufacturer_name: "_TZ3210_p68kms0l" },
    ],
    model: "RB-SRAIN01",
    vendor: "Tuya",
    description: "Solar rain sensor",

    exposes: [
        e::numeric("illuminance_raw", access::STATE).with_unit("mV").with_description("Raw measured illuminance"),
        e::numeric("illuminance_average_20min", access::STATE).with_unit("mV").with_description("Illuminance average for the last 20 minutes"),
        e::numeric("illuminance_maximum_today", access::STATE).with_unit("mV").with_description("Illuminance maximum for the last 24 hours"),
        e::binary("cleaning_reminder", access::STATE, true, false).with_description("Cleaning reminder"),
        e::numeric("rain_intensity", access::STATE).with_unit("mV").with_description("Rainfall intensity"),
    ],

    extend: [
        ias_zone_alarm(#{ zone_type: "rain", zone_attributes: ["alarm_1"] }),
        battery(#{ percentage_reporting: true }),
        without_to_zigbee(tuya::datapoints([
            [4, "battery", "raw"],
            [101, "illuminance_raw", "raw"],
            [102, "illuminance_average_20min", "raw"],
            [103, "illuminance_maximum_today", "raw"],
            [104, "cleaning_reminder", "trueFalse1"],
            [105, "rain_intensity", "raw"],
        ])),
    ],
});
