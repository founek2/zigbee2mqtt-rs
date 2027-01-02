// Siterwell GS361A-H04 — Radiator valve with thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/siterwell.ts, "GS361A-H04").

device(#{
    // "hrtiq0x", "hrtiq0x\u0000", "s5v5jor", "s5v5jor\u0000", "wwdxjbx", "wwdxjbx\u0000": from ZHA (zhaquirks/tuya/ts0601_trv.py, zha-quirks 2.6.0), not in zigbee2mqtt.
    zigbee_model: ["ivfvd7h", "eaxp72v\u0000", "kfvq6avy\u0000", "fvq6avy\u0000", "fvq6avy", "zk78ptr\u0000", "4yfvweb\u0000", "hrtiq0x", "hrtiq0x\u0000", "s5v5jor", "s5v5jor\u0000", "wwdxjbx", "wwdxjbx\u0000"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_zivfvd7h" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_kfvq6avy" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_hhrtiq0x" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ps5v5jor" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_jeaxp72v" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_owwdxjbx" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_2cs6g9i7" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_04yfvweb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_lrznf59v" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_woww89ip" },
        // The IDs below are from ZHA (zhaquirks/tuya/ts0601_trv.py, zha-quirks 2.6.0), not in zigbee2mqtt.
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_czk78ptr" },
    ],
    model: "GS361A-H04",
    vendor: "Siterwell",
    description: "Radiator valve with thermostat",
    white_label: [
        #{ vendor: "Essentials", model: "120112", description: "Smart home heizkörperthermostat premium" },
        #{ vendor: "Tuya", model: "GTZ02", description: "Głowica termostatyczna" },
        #{ vendor: "Revolt", model: "NX-4911", description: "Thermostatic Radiator Valve Controller" },
        #{ vendor: "Unitec", model: "30946", description: "Thermostatic Radiator Valve Controller" },
        #{ vendor: "Tesla Smart", model: "TSL-TRV-GS361A", description: "Thermostatic Radiator Valve Controller" },
        #{ vendor: "Nedis", model: "ZBHTR10WT", description: "Thermostatic Radiator Valve Controller" },
        #{ vendor: "TCP Smart", model: "TBUWTRV", description: "Smart Thermostatic Radiator Valve" },
        #{ vendor: "Brennenstuhl", model: "HT CZ 01", description: "Radiator thermostat", fingerprint: [#{ manufacturer_name: "_TZE200_lrznf59v" }] },
        #{ vendor: "Appartme", model: "APRM-04-001", description: "Głowica termostatyczna" },
    ],

    exposes: [
        e::child_lock(),
        e::window_detection(),
        e::battery(),
        e::valve_detection(),
        e::climate().with_setpoint("current_heating_setpoint", 5, 30, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_system_mode(["off", "auto", "heat"], access::STATE_SET, "Mode of this device").with_running_state(["idle", "heat"], access::STATE, "The current running state"),
    ],

    from_zigbee: [tuya::fz_tuya_thermostat(#{ "presets": #{ "0": "away", "1": "schedule", "2": "manual", "3": "comfort", "4": "eco", "5": "boost", "6": "complex" }, "preset_to_system_mode": #{ "0": "off", "1": "auto", "2": "heat" } })],
    to_zigbee: [tuya::tz_tuya_thermostat_child_lock(), tuya::tz_siterwell_thermostat_window_detection(), tuya::tz_tuya_thermostat_valve_detection(), tuya::tz_tuya_thermostat_current_heating_setpoint(), tuya::tz_tuya_thermostat_system_mode(#{ "system_modes": #{ "0": "off", "1": "auto", "2": "heat" } }), tuya::tz_tuya_thermostat_auto_lock(), tuya::tz_tuya_thermostat_calibration(), tuya::tz_tuya_thermostat_min_temp(), tuya::tz_tuya_thermostat_max_temp(), tuya::tz_tuya_thermostat_comfort_temp(), tuya::tz_tuya_thermostat_eco_temp(), tuya::tz_tuya_thermostat_force(), tuya::tz_tuya_thermostat_preset(#{ "presets": #{ "0": "away", "1": "schedule", "2": "manual", "3": "comfort", "4": "eco", "5": "boost", "6": "complex" } }), tuya::tz_tuya_thermostat_boost_time()],
});
