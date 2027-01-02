// Saswell SEA801-Zigbee/SEA802-Zigbee — Thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/saswell.ts, "SEA801-Zigbee/SEA802-Zigbee").

device(#{
    fingerprint: [
        #{ model_id: "GbxAXL2\u0000", manufacturer_name: "_TYST11_KGbxAXL2" },
        #{ model_id: "uhszj9s\u0000", manufacturer_name: "_TYST11_zuhszj9s" },
        #{ model_id: "88teujp\u0000", manufacturer_name: "_TYST11_c88teujp" },
        #{ model_id: "w7cahqs\u0000", manufacturer_name: "_TYST11_yw7cahqs" },
        #{ model_id: "w7cahqs", manufacturer_name: "_TYST11_yw7cahqs" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_c88teujp" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_yw7cahqs" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_azqp6ssj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_zuhszj9s" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_9gvruqf5" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_zr9c0day" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_0dvm9mva" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_0dvm9mva" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_h4cgnbzg" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_gd4rvykv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_exfrnlow" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_9m4kmbfu" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_9m4kmbfu" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_3yp57tby" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_3yp57tby" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_7p8ugv8d" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_3yp57tby" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_3yp57tby" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_3ymoslep" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_3ymoslep" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_3ymoslep" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_3ymoslep" },
        #{ model_id: "aj4jz0i\u0000", manufacturer_name: "_TYST11_caj4jz0i" },
        // The IDs below are from ZHA (zhaquirks/tuya/tuya_trv.py, zha-quirks 2.6.0), not in zigbee2mqtt.
        #{ model_id: "zqp6ssj", manufacturer_name: "_TYST11_azqp6ssj" },
        #{ model_id: "zqp6ssj\u0000", manufacturer_name: "_TYST11_azqp6ssj" },
        #{ model_id: "gvruqf5", manufacturer_name: "_TYST11_9gvruqf5" },
        #{ model_id: "gvruqf5\u0000", manufacturer_name: "_TYST11_9gvruqf5" },
    ],
    model: "SEA801-Zigbee/SEA802-Zigbee",
    vendor: "Saswell",
    description: "Thermostatic radiator valve",
    white_label: [
        #{ vendor: "HiHome", model: "WZB-TRVL" },
        #{ vendor: "Hama", model: "00176592" },
        #{ vendor: "Maginon", model: "WT-1" },
        #{ vendor: "RTX", model: "ZB-RT1" },
        #{ vendor: "SETTI+", model: "TRV001" },
        #{ vendor: "Royal Thermo", model: "RTE 77.001B" },
        #{ vendor: "Nous", model: "H1Z", description: "Thermostatic radiator valve", fingerprint: [#{ manufacturer_name: "_TZE2841000000_3yp57tby" }, #{ manufacturer_name: "_TZE200_3ymoslep" }, #{ manufacturer_name: "_TZE204_3ymoslep" }, #{ manufacturer_name: "_TZE284_3ymoslep" }, #{ manufacturer_name: "_TZE2841000000_3ymoslep" }] },
    ],

    exposes: [
        e::battery_low(),
        e::binary("anti_scaling", access::STATE_SET, "ON", "OFF").with_description("Enables/disables bi-weekly anti-scaling feature"),
        e::window_detection(),
        e::child_lock(),
        e::away_mode(),
        e::binary("heating", access::STATE, "ON", "OFF").with_description("Device valve is open or closed (heating or not)"),
        e::climate().with_setpoint("current_heating_setpoint", 5, 30, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_system_mode(["off", "heat", "auto"], access::STATE_SET, "Mode of this device").with_running_state(["idle", "heat"], access::STATE, "The current running state").with_local_temperature_calibration(-6, 6, 1, access::STATE_SET),
    ],

    from_zigbee: [tuya::fz_saswell_thermostat(), tuya::fz_weekly_schedule(#{ "max_transitions": 4, "supported_modes": [1], "conversion": "saswell" })],
    to_zigbee: [tuya::tz_saswell_thermostat_current_heating_setpoint(), tuya::tz_saswell_thermostat_mode(), tuya::tz_saswell_thermostat_away(), tuya::tz_saswell_thermostat_child_lock(), tuya::tz_saswell_thermostat_window_detection(), tuya::tz_saswell_thermostat_frost_detection(), tuya::tz_saswell_thermostat_calibration(), tuya::tz_saswell_thermostat_anti_scaling(), tuya::tz_weekly_schedule(#{ "max_transitions": 4, "supported_modes": [1], "conversion": "saswell" })],

    extend: [
        tuya::base(#{ bind_basic_on_configure: true, time_start: "1970" }),
    ],
});
