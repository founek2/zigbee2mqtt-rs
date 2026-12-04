// Tuya TS0203 — Door/window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts). It matches every
// TS0203 by its zigbee model; the whitelabel Nous E3 (`_TZ3000_v7chgqso`) is `devices/nous/e3.rhai`.

device(#{
    zigbee_model: ["TS0203", "AY-101Z"],
    model: "TS0203",
    vendor: "Tuya",
    description: "Door/window sensor",
    white_label: [
        #{ vendor: "CR Smart Home", model: "TS0203" },
        #{ vendor: "Tuya", model: "iH-F001" },
        #{ vendor: "Tesla Smart", model: "TSL-SEN-DOOR" },
        #{ vendor: "Cleverio", model: "SS100" },
        #{ vendor: "AOYAN", model: "AY-101Z", description: "Door/window sensor", fingerprint: [#{ model_id: "AY-101Z", manufacturer_name: "AOYAN  " }] },
        #{ vendor: "Niceboy", model: "ORBIS Windows & Door Sensor", description: "Door sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_qrldbmfn" }] },
        #{ vendor: "Tuya", model: "ZD06", description: "Door window sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_rcuyhwe3" }, #{ manufacturer_name: "_TZ3000_996rpfy6" }] },
        #{ vendor: "Tuya", model: "ZD08", description: "Door sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_7d8yme6f" }] },
        #{ vendor: "Tuya", model: "MC500A", description: "Door sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_2mbfxlzr" }] },
        #{ vendor: "Tuya", model: "19DZT", description: "Door sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_n2egfsli" }] },
        #{ vendor: "Tuya", model: "DS04", description: "Door sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_yfekcy3n" }] },
        #{ vendor: "Moes", model: "ZSS-JM-GWM-C-MS", description: "Smart door and window sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_decxrtwa" }] },
        #{ vendor: "Moes", model: "ZSS-S01-GWM-C-MS", description: "Door/window alarm sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_8yhypbo7" }] },
        #{ vendor: "Moes", model: "ZSS-X-GWM-C", description: "Door/window magnetic sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_gntwytxo" }] },
        #{ vendor: "Luminea", model: "ZX-5232", description: "Smart door and window sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_4ugnzsli" }] },
        #{ vendor: "QA", model: "QASD1", description: "Door sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_udyjylt7" }] },
        // Nous E3: its own script
        #{ vendor: "Woox", model: "R7047", description: "Smart Door & Window Sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_timx9ivq" }] },
        #{ vendor: "Wing", model: "WZDA1", description: "Door sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_rid8lzvo" }] },
        #{ vendor: "Mowe", model: "MW811D", description: "Door and window sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_0lvv1d5b" }] },
    ],
    // the reported battery percentage is usually wrong; the voltage curve matches ZHA
    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery(#{ voltage_to_percentage: "3V_1500_2800" }), fz::ias_contact_alarm_1_report()],
    configure: [
        // fails for some
        zcl::attempt([
            zcl::bind("genPowerCfg", #{ endpoint: 1 }),
            zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
            zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
            zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
            zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        ]),
        zcl::unbind_if_bound("genPollCtrl", #{ endpoint: 1 }),
    ],
    device_exposes: [
        e::contact(),
        e::numeric("battery", access::STATE).with_unit("%").with_value_min(0).with_value_max(100).with_description("Remaining battery in %, can take up to 24 hours before reported").with_category("diagnostic"),
        e::numeric("voltage", access::STATE).with_unit("mV").with_description("Voltage of the battery in millivolts").with_category("diagnostic"),
        // manufacturers without a tamper sensor
        e::unless_manufacturer(e::binary("tamper", access::STATE, true, false).with_description("Indicates whether the device is tampered"), ["_TZ3000_rcuyhwe3", "_TZ3000_996rpfy6", "_TZ3000_2mbfxlzr", "_TZ3000_n2egfsli", "_TZ3000_yfekcy3n", "_TZ3000_bpkijo14", "_TZ3000_gntwytxo", "_TZ3000_4ugnzsli", "_TZ3000_timx9ivq", "_TZ3000_t3vvhrmh"]),
        e::unless_manufacturer(e::binary("battery_low", access::STATE, true, false).with_description("Indicates if the battery of this device is almost empty").with_category("diagnostic"), ["_TZ3000_26fmupbb", "_TZ3000_oxslv1c9", "_TZ3000_osu834un", "_TZ3000_timx9ivq"]),
    ],
});
