// Tuya TS0001_power — Switch with power monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0001_power").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_xkap8wtb" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_qnejhcsu" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_x3ewpzyr" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_mkhkxx1p" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_tgddllx4" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_kqvb5akv" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_q8r0bbvy" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_g92baclx" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_qlai3277" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_qaabwu5c" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_qorepo2x" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_ikuxinvo" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_hzlsaltw" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_jsfzkftc" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_0ghwhypc" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_1adss9de" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_x8mbwtsz" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_iktiy8ue" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_zojh9vz7" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_gsat0axs" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_olo5jhjk" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_ahvrgyac" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_g5pzotdr" },
    ],
    model: "TS0001_power",
    vendor: "Tuya",
    description: "Switch with power monitoring",
    white_label: [
        #{ vendor: "Nous", model: "B2Z", description: "1 gang switch with power monitoring", fingerprint: [#{ manufacturer_name: "_TZ3000_qlai3277" }, #{ manufacturer_name: "_TZ3000_ahvrgyac" }] },
        #{ vendor: "Colorock", model: "CR-MNZ1", description: "1 gang switch 30A with power monitoring", fingerprint: [#{ manufacturer_name: "_TZ3000_tgddllx4" }] },
        #{ vendor: "Nous", model: "L6Z", description: "Switch with power monitoring", fingerprint: [#{ manufacturer_name: "_TZ3000_qaabwu5c" }, #{ manufacturer_name: "_TZ3000_1adss9de" }] },
        #{ vendor: "Tuya", model: "XSH01A", description: "1 gang switch", fingerprint: [#{ manufacturer_name: "_TZ3000_x3ewpzyr" }] },
        #{ vendor: "Moes", model: "ZM-104-M-16AM", description: "1 gang switch with power monitoring", fingerprint: [#{ manufacturer_name: "_TZ3000_x8mbwtsz" }] },
        #{ vendor: "Nous", model: "B5Z", description: "1 gang switch with power monitoring", fingerprint: [#{ manufacturer_name: "_TZ3000_iktiy8ue" }] },
        #{ vendor: "MoveSmart", model: "MS-M2Z", description: "1 Gang Switch with Power Monitoring", fingerprint: [#{ manufacturer_name: "_TZ3000_g5pzotdr" }] },
    ],
    ota: true,

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
        e::enum_("switch_type", access::ALL, ["toggle", "state", "momentary"]).with_description("Type of the switch").with_category("config"),
        e::enum_("power_outage_memory", access::ALL, ["on", "off", "restore"]).with_description("Recover state after power outage"),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering(), tuya::fz_power_outage_memory(), tuya::fz_switch_type()],
    to_zigbee: [tz::on_off(), tuya::tz_power_on_behavior_1(), tuya::tz_switch_type()],

    extend: [
        tuya::base(),
        tuya::electricity_measurement_poll(#{ electrical_measurement: #{ any: [#{ manufacturer_name: ["_TZ3000_x3ewpzyr", "_TZ3000_xkap8wtb"], app_version: [162, 100], all: true }, #{ manufacturer_name: ["_TZ3000_mkhkxx1p", "_TZ3000_kqvb5akv"], app_version: [74], all: true }, #{ manufacturer_name: ["_TZ3000_tgddllx4"] }] }, metering: #{ any: [#{ manufacturer_name: ["_TZ3000_x3ewpzyr", "_TZ3000_xkap8wtb"], app_version: [162, 100], all: true }, #{ manufacturer_name: ["_TZ3000_mkhkxx1p", "_TZ3000_kqvb5akv"], app_version: [74], all: true }, #{ manufacturer_name: ["_TZ3000_tgddllx4"] }] } }),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::if_device(#{ any: [#{ manufacturer_name: ["_TZ3000_x3ewpzyr", "_TZ3000_xkap8wtb"], app_version: [162, 100], all: true }, #{ manufacturer_name: ["_TZ3000_mkhkxx1p", "_TZ3000_kqvb5akv"], app_version: [74], all: true }, #{ manufacturer_name: ["_TZ3000_tgddllx4"] }] }, [
            zcl::bind("genOnOff", #{ endpoint: 1 }),
        ], [
            zcl::bind("genOnOff", #{ endpoint: 1 }),
            zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
            zcl::bind("seMetering", #{ endpoint: 1 }),
            zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 5, #{ endpoint: 1 }),
            zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 50, #{ endpoint: 1 }),
            zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 10, #{ endpoint: 1 }),
            zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 1 }),
        ]),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
